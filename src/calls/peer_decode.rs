//! Decodes the peer's standard Opus on a thread of its own, between the
//! backend's audio socket and the render thread. Decoding at 48 kHz with Deep
//! PLC, NoLACE and the bandwidth extension (twice for a stereo peer) takes
//! long enough on a slow PC that the render thread, which has to hand the
//! sound card audio every 10 ms, missed its turns when it decoded too: the
//! card then played gaps and the backlog behind them made the call lag.
//!
//! The jitter buffer is shared: this thread pushes packets and decodes what is
//! due, and the render thread only asks it to fill in when it has run dry,
//! without ever waiting for it (see Playout::next).

use std::{
	collections::VecDeque,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use crate::calls::opus_jitter::OpusJitter;

/// The peer's jitter buffer, shared by the decode and render threads.
pub(crate) type SharedJitter = Arc<Mutex<OpusJitter>>;

/// What the backend sends the playout: audio it decoded (MLow, group mixes),
/// or one of the peer's standard Opus packets; and what the decode thread
/// passes on to the render thread.
pub(crate) enum Incoming {
	Pcm(Vec<f32>),
	Opus {
		sequence: u16,
		timestamp: u32,
		packet: Vec<u8>,
	},
	/// The same from one of the people in a group call, told apart by SSRC.
	GroupOpus {
		ssrc: u32,
		sequence: u16,
		timestamp: u32,
		packet: Vec<u8>,
	},
	/// The call's audio rate changed (16000, 24000 or 48000).
	AudioRate(u32),
	/// Whether to encode with DTX ([4][on u8]).
	AudioDTX(bool),
	/// A new Opus stream: the render thread fills in from this jitter buffer
	/// when it runs dry.
	OpusStream(SharedJitter),
	/// Opus already decoded, at the playout rate, with its stereo side.
	Decoded {
		pcm: Vec<f32>,
		side: Vec<f32>,
	},
	/// The same for one person of a group call, with the jitter buffer that
	/// fills in for them (`pcm` is empty when the packet can't be decoded yet).
	GroupDecoded {
		ssrc: u32,
		jitter: SharedJitter,
		pcm: Vec<f32>,
		side: Vec<f32>,
	},
	/// That person of a group call hasn't sent anything for a while.
	GroupGone(u32),
}

/// A person of a group call who sends nothing for this long (muted without
/// DTX packets, or gone) loses their decoder; the next packet starts a new one.
const GROUP_STREAM_IDLE: Duration = Duration::from_secs(30);
/// With more people than this sending at once, they are decoded without Deep
/// PLC, NoLACE and the bandwidth extension, which cost several times the plain
/// decoding for each of them.
const MAX_ENHANCED_STREAMS: usize = 4;

struct GroupStream {
	ssrc: u32,
	jitter: SharedJitter,
	last_packet: Instant,
}

/// The decode thread's state: the current Opus stream, if any.
pub(crate) struct PeerDecoder {
	rate: u32,
	jitter: Option<SharedJitter>,
	/// The people of a group call who send Opus.
	group: Vec<GroupStream>,
	out: VecDeque<f32>,
	began: Instant,
}

impl Drop for PeerDecoder {
	fn drop(&mut self) {
		if self.jitter.is_some() {
			crate::calls::opus_jitter::clear_audio_clock();
		}
	}
}

impl PeerDecoder {
	pub(crate) fn new(rate: u32) -> Self {
		Self { rate, jitter: None, group: Vec::new(), out: VecDeque::new(), began: Instant::now() }
	}

	/// Turns one item from the backend into what the render thread gets,
	/// handed to `send` in order. `enhanced`: Deep PLC, NoLACE and the
	/// bandwidth extension are on.
	pub(crate) fn handle(&mut self, item: Incoming, enhanced: bool, send: &mut impl FnMut(Incoming)) {
		self.handle_at(Instant::now(), item, enhanced, send);
	}

	/// `handle` for an item that came at `now`.
	pub(crate) fn handle_at(&mut self, now: Instant, item: Incoming, enhanced: bool, send: &mut impl FnMut(Incoming)) {
		let clock = now.duration_since(self.began).as_millis() as i64;
		match item {
			Incoming::Opus { sequence, timestamp, packet } => {
				if self.jitter.is_none() {
					match OpusJitter::new(self.rate) {
						Ok(mut jitter) => {
							jitter.publish_clock();
							crate::calls::audio::log_line(
								"playout: the peer sends standard Opus; decoding it at 48 kHz (Deep PLC, NoLACE, bandwidth extension) on the decode thread",
							);
							let shared = Arc::new(Mutex::new(jitter));
							self.jitter = Some(shared.clone());
							send(Incoming::OpusStream(shared));
						}
						Err(e) => {
							crate::calls::audio::log_line(&format!("playout: no Opus decoder: {e}"));
							return;
						}
					}
				}
				let Some(shared) = self.jitter.as_ref() else { return };
				// Held while the result is handed on, so the render thread
				// never fills in for audio that is decoded but not yet queued.
				let mut jitter = shared.lock().unwrap_or_else(|e| e.into_inner());
				jitter.set_enhanced(enhanced);
				jitter.note_arrival(clock, timestamp);
				jitter.push(sequence, timestamp, packet);
				jitter.drain_ready(&mut self.out);
				let side: Vec<f32> = jitter.side.drain(..).collect();
				if !self.out.is_empty() || !side.is_empty() {
					send(Incoming::Decoded { pcm: self.out.drain(..).collect(), side });
				}
			}
			Incoming::GroupOpus { ssrc, sequence, timestamp, packet } => {
				self.end_stream();
				self.handle_group(now, ssrc, sequence, timestamp, packet, enhanced, send);
			}
			Incoming::Pcm(frame) => {
				// Decoded audio again (MLow, or a group's mix): the Opus
				// stream, if there was one, is over.
				self.end_stream();
				send(Incoming::Pcm(frame));
			}
			other => send(other),
		}
	}

	/// The 1:1 call's Opus stream is over.
	fn end_stream(&mut self) {
		if self.jitter.take().is_some() {
			crate::calls::opus_jitter::clear_audio_clock();
		}
	}

	/// A packet of one person of a group call: everyone has a jitter buffer
	/// of their own, as in WhatsApp's engine, and the render thread adds them up.
	#[allow(clippy::too_many_arguments)]
	fn handle_group(
		&mut self,
		now: Instant,
		ssrc: u32,
		sequence: u16,
		timestamp: u32,
		packet: Vec<u8>,
		enhanced: bool,
		send: &mut impl FnMut(Incoming),
	) {
		let clock = now.duration_since(self.began).as_millis() as i64;
		self.group.retain(|stream| {
			let keep = stream.ssrc == ssrc || now.duration_since(stream.last_packet) < GROUP_STREAM_IDLE;
			if !keep {
				send(Incoming::GroupGone(stream.ssrc));
			}
			keep
		});
		let at = match self.group.iter().position(|stream| stream.ssrc == ssrc) {
			Some(at) => at,
			None => match OpusJitter::new(self.rate) {
				Ok(jitter) => {
					crate::calls::audio::log_line(&format!(
						"playout: a person of the group sends Opus (stream {ssrc})"
					));
					self.group.push(GroupStream { ssrc, jitter: Arc::new(Mutex::new(jitter)), last_packet: now });
					self.group.len() - 1
				}
				Err(e) => {
					crate::calls::audio::log_line(&format!("playout: no Opus decoder: {e}"));
					return;
				}
			},
		};
		let enhanced = enhanced && self.group.len() <= MAX_ENHANCED_STREAMS;
		let stream = &mut self.group[at];
		stream.last_packet = now;
		// Held while the result is handed on, as for a 1:1 call.
		let mut jitter = stream.jitter.lock().unwrap_or_else(|e| e.into_inner());
		jitter.set_enhanced(enhanced);
		jitter.note_arrival(clock, timestamp);
		jitter.push(sequence, timestamp, packet);
		jitter.drain_ready(&mut self.out);
		let side: Vec<f32> = jitter.side.drain(..).collect();
		send(Incoming::GroupDecoded { ssrc, jitter: stream.jitter.clone(), pcm: self.out.drain(..).collect(), side });
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::audio::libopus::{Application, Bitrate, Channels, Encoder};

	fn packets(count: usize) -> Vec<Vec<u8>> {
		let mut encoder = Encoder::new(16000, Channels::Mono, Application::Voip).unwrap();
		encoder.set_bitrate(Bitrate::Bits(24000)).unwrap();
		(0..count)
			.map(|n| {
				let pcm: Vec<f32> = (n * 960..(n + 1) * 960)
					.map(|i| 0.3 * (2.0 * std::f32::consts::PI * 210.0 * i as f32 / 16000.0).sin())
					.collect();
				let mut out = vec![0u8; 1275];
				let len = encoder.encode_float(&pcm, &mut out).unwrap();
				out.truncate(len);
				out
			})
			.collect()
	}

	#[test]
	fn opus_is_decoded_here_and_handed_on_in_order() {
		let mut decoder = PeerDecoder::new(48000);
		let mut sent = Vec::new();
		for (n, packet) in packets(3).into_iter().enumerate() {
			decoder.handle(
				Incoming::Opus { sequence: n as u16, timestamp: (n * 960) as u32, packet },
				true,
				&mut |item| sent.push(item),
			);
		}
		assert!(matches!(sent[0], Incoming::OpusStream(_)), "the stream wasn't announced first");
		let decoded: usize = sent
			.iter()
			.map(|item| match item {
				Incoming::Decoded { pcm, side } => {
					assert_eq!(pcm.len(), side.len());
					pcm.len()
				}
				_ => 0,
			})
			.sum();
		assert_eq!(decoded, 3 * 960 * 3);
	}

	#[test]
	fn decoded_audio_ends_the_opus_stream() {
		let mut decoder = PeerDecoder::new(48000);
		let mut sent = Vec::new();
		let p = packets(2);
		decoder.handle(Incoming::Opus { sequence: 0, timestamp: 0, packet: p[0].clone() }, true, &mut |i| sent.push(i));
		decoder.handle(Incoming::Pcm(vec![0.0; 960]), true, &mut |i| sent.push(i));
		decoder
			.handle(Incoming::Opus { sequence: 1, timestamp: 960, packet: p[1].clone() }, true, &mut |i| sent.push(i));
		let streams = sent.iter().filter(|i| matches!(i, Incoming::OpusStream(_))).count();
		assert_eq!(streams, 2, "a stream after PCM must start afresh");
	}

	#[test]
	fn a_person_who_stopped_sending_is_let_go() {
		let mut decoder = PeerDecoder::new(48000);
		let p = packets(2);
		let mut sent = Vec::new();
		let mut feed = |decoder: &mut PeerDecoder, ssrc, n: usize| {
			decoder.handle(
				Incoming::GroupOpus { ssrc, sequence: n as u16, timestamp: (n * 960) as u32, packet: p[n].clone() },
				true,
				&mut |i| sent.push(i),
			);
		};
		feed(&mut decoder, 1, 0);
		feed(&mut decoder, 2, 0);
		let Some(long_ago) = Instant::now().checked_sub(GROUP_STREAM_IDLE) else { return };
		decoder.group[0].last_packet = long_ago;
		feed(&mut decoder, 2, 1);
		assert_eq!(decoder.group.len(), 1);
		assert!(sent.iter().any(|i| matches!(i, Incoming::GroupGone(1))));
	}
}
