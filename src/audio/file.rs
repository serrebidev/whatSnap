use std::{
	num::{NonZeroU16, NonZeroU32},
	sync::mpsc::{Receiver, SyncSender, sync_channel},
	time::Duration,
};

use rodio::Source;
use windows::{
	Win32::{
		Media::MediaFoundation::{
			IMFSample, IMFSourceReader, MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_MAJOR_TYPE,
			MF_MT_SUBTYPE, MF_PD_DURATION, MF_SOURCE_READER_ALL_STREAMS, MF_SOURCE_READER_FIRST_AUDIO_STREAM,
			MF_SOURCE_READER_MEDIASOURCE, MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED, MF_SOURCE_READERF_ENDOFSTREAM,
			MFAudioFormat_Float, MFCreateMediaType, MFCreateSourceReaderFromURL, MFMediaType_Audio,
		},
		System::{
			Com::{
				COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize,
				StructuredStorage::{PROPVARIANT, PropVariantToUInt64},
			},
			Variant::VT_I8,
		},
	},
	core::{GUID, HSTRING},
};

use crate::{
	audio::opus_file::{self, OpusFileSource},
	media::foundation,
};

const CHUNKS_AHEAD: usize = 8;

pub(crate) fn open(path: &str, start: Duration) -> Option<Box<dyn Source + Send>> {
	if is_ogg_opus(path) {
		return Some(Box::new(OpusFileSource::open_at(path, start)?));
	}
	MfSource::open(path, start).map(|s| Box::new(s) as Box<dyn Source + Send>)
}

pub(crate) fn duration(path: &str) -> Option<Duration> {
	if is_ogg_opus(path) {
		return opus_file::duration(path);
	}
	let _com = ComGuard::new();
	foundation::ensure_started();
	unsafe { open_reader(path).ok().and_then(|reader| reader_duration(&reader)) }
}

fn is_ogg_opus(path: &str) -> bool {
	use std::io::Read;
	let mut head = [0u8; 36];
	std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok()
		&& &head[0..4] == b"OggS"
		&& &head[28..36] == b"OpusHead"
}

struct ComGuard(bool);

impl ComGuard {
	fn new() -> Self {
		ComGuard(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
	}
}

impl Drop for ComGuard {
	fn drop(&mut self) {
		if self.0 {
			unsafe { CoUninitialize() };
		}
	}
}

const AUDIO_STREAM: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;

unsafe fn open_reader(path: &str) -> windows::core::Result<IMFSourceReader> {
	unsafe {
		let reader = MFCreateSourceReaderFromURL(&HSTRING::from(path), None)?;
		reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
		reader.SetStreamSelection(AUDIO_STREAM, true)?;
		let float = MFCreateMediaType()?;
		float.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
		float.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_Float)?;
		reader.SetCurrentMediaType(AUDIO_STREAM, None, &float)?;
		Ok(reader)
	}
}

unsafe fn reader_duration(reader: &IMFSourceReader) -> Option<Duration> {
	unsafe {
		let value = reader.GetPresentationAttribute(MF_SOURCE_READER_MEDIASOURCE.0 as u32, &MF_PD_DURATION).ok()?;
		let ticks = PropVariantToUInt64(&value).ok()?;
		Some(Duration::from_nanos(ticks.saturating_mul(100)))
	}
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Format {
	channels: NonZeroU16,
	sample_rate: NonZeroU32,
}

struct MfSource {
	chunks: Receiver<Vec<f32>>,
	chunk: Vec<f32>,
	at: usize,
	format: Format,
	duration: Option<Duration>,
}

impl MfSource {
	fn open(path: &str, start: Duration) -> Option<MfSource> {
		let (format_tx, format_rx) = sync_channel(1);
		let (chunk_tx, chunks) = sync_channel(CHUNKS_AHEAD);
		let path = path.to_string();
		crate::util::spawn_named("audio file decode", move || {
			let _com = ComGuard::new();
			foundation::ensure_started();
			unsafe { decode(&path, start, &format_tx, &chunk_tx) };
		});
		let (format, duration) = format_rx.recv().ok()?;
		Some(MfSource { chunks, chunk: Vec::new(), at: 0, format, duration })
	}
}

unsafe fn current_format(reader: &IMFSourceReader) -> Option<Format> {
	unsafe {
		let media_type = reader.GetCurrentMediaType(AUDIO_STREAM).ok()?;
		Some(Format {
			channels: NonZeroU16::new(media_type.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).ok()? as u16)?,
			sample_rate: NonZeroU32::new(media_type.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).ok()?)?,
		})
	}
}

/// The format goes out with the first decoded samples, not before: Media
/// Foundation only knows it for certain then. It opens a low-rate mono AAC
/// file as stereo at twice the rate, in case it is HE-AAC, and played like
/// that an ordinary one is four times too fast.
unsafe fn decode(
	path: &str,
	start: Duration,
	format_tx: &SyncSender<(Format, Option<Duration>)>,
	chunk_tx: &SyncSender<Vec<f32>>,
) {
	unsafe {
		let Ok(reader) = open_reader(path) else { return };
		let Some(mut format) = current_format(&reader) else { return };
		let duration = reader_duration(&reader);
		if !start.is_zero() {
			let mut position = PROPVARIANT::default();
			let inner = &mut *position.Anonymous.Anonymous;
			inner.vt = VT_I8;
			inner.Anonymous.hVal = (start.as_nanos() / 100).min(i64::MAX as u128) as i64;
			let _ = reader.SetCurrentPosition(&GUID::zeroed(), &position);
		}
		let mut told: Option<Format> = None;
		loop {
			let mut flags = 0u32;
			let mut sample: Option<IMFSample> = None;
			let read = reader.ReadSample(AUDIO_STREAM, 0, None, Some(&mut flags), None, Some(&mut sample));
			// The flag comes with the first sample in the new format.
			if flags & (MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32) != 0
				&& let Some(changed) = current_format(&reader)
			{
				format = changed;
			}
			let chunk = sample.and_then(|s| sample_floats(&s)).filter(|c| !c.is_empty());
			let ended = read.is_err() || flags & (MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0;
			if told.is_none() && (chunk.is_some() || ended) {
				if format_tx.send((format, duration)).is_err() {
					return;
				}
				told = Some(format);
			}
			if let (Some(chunk), Some(told)) = (chunk, told)
				&& chunk_tx.send(refit(chunk, format, told)).is_err()
			{
				return;
			}
			if ended {
				return;
			}
		}
	}
}

/// Turns samples of a file whose format changed on the way into the format it
/// started with, the one the player was told.
fn refit(samples: Vec<f32>, from: Format, to: Format) -> Vec<f32> {
	if from == to {
		return samples;
	}
	let (from_channels, to_channels) = (from.channels.get() as usize, to.channels.get() as usize);
	let frames = samples.len() / from_channels;
	if frames == 0 {
		return Vec::new();
	}
	let at = |frame: usize, channel: usize| {
		let frame = &samples[frame * from_channels..][..from_channels];
		if to_channels == 1 {
			frame.iter().sum::<f32>() / from_channels as f32
		} else {
			frame[channel.min(from_channels - 1)]
		}
	};
	let step = from.sample_rate.get() as f64 / to.sample_rate.get() as f64;
	let out_frames = (frames as f64 / step).round() as usize;
	let mut out = Vec::with_capacity(out_frames * to_channels);
	for n in 0..out_frames {
		let position = n as f64 * step;
		let first = (position as usize).min(frames - 1);
		let second = (first + 1).min(frames - 1);
		let part = (position - first as f64) as f32;
		for channel in 0..to_channels {
			let (a, b) = (at(first, channel), at(second, channel));
			out.push(a + (b - a) * part.min(1.0));
		}
	}
	out
}

unsafe fn sample_floats(sample: &IMFSample) -> Option<Vec<f32>> {
	unsafe {
		let buffer = sample.ConvertToContiguousBuffer().ok()?;
		let mut ptr: *mut u8 = std::ptr::null_mut();
		let mut len = 0u32;
		buffer.Lock(&mut ptr, None, Some(&mut len)).ok()?;
		let floats = if ptr.is_null() {
			Vec::new()
		} else {
			std::slice::from_raw_parts(ptr as *const f32, len as usize / 4).to_vec()
		};
		let _ = buffer.Unlock();
		Some(floats)
	}
}

impl Iterator for MfSource {
	type Item = f32;

	fn next(&mut self) -> Option<f32> {
		if self.at == self.chunk.len() {
			self.chunk = self.chunks.recv().ok()?;
			self.at = 0;
		}
		self.at += 1;
		Some(self.chunk[self.at - 1])
	}
}

impl Source for MfSource {
	fn current_span_len(&self) -> Option<usize> {
		// The format never changes mid-file: `refit` sees to that.
		None
	}

	fn channels(&self) -> rodio::ChannelCount {
		self.format.channels
	}

	fn sample_rate(&self) -> rodio::SampleRate {
		self.format.sample_rate
	}

	fn total_duration(&self) -> Option<Duration> {
		self.duration
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// How long a file plays, and the pitch of the tone in it.
	fn played(name: &str, data: &[u8], start: Duration) -> (f64, f64) {
		let path = std::env::temp_dir().join(format!("whatsnap_{}_{}_{name}", std::process::id(), start.as_millis()));
		std::fs::write(&path, data).unwrap();
		let source = MfSource::open(path.to_str().unwrap(), start).unwrap();
		let (channels, rate) = (source.format.channels.get() as usize, source.format.sample_rate.get() as f64);
		let first: Vec<f32> = source.step_by(channels).collect();
		let _ = std::fs::remove_file(&path);
		let seconds = first.len() as f64 / rate;
		let cycles = first.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
		(seconds, cycles as f64 / seconds)
	}

	/// One second of a 440 Hz tone, mono at 16 kHz: it played in a quarter of
	/// a second.
	#[test]
	fn low_rate_aac_plays_at_its_own_speed() {
		let file = include_bytes!("testdata/low-rate.m4a");
		let (seconds, pitch) = played("low-rate.m4a", file, Duration::ZERO);
		assert!((0.95..1.2).contains(&seconds), "played for {seconds} s");
		assert!((400.0..480.0).contains(&pitch), "pitch {pitch} Hz");
		let (seconds, _) = played("low-rate.m4a", file, Duration::from_millis(500));
		assert!((0.4..0.75).contains(&seconds), "from the middle: {seconds} s");
	}

	/// 0.3 s in stereo at 48 kHz, then 1 s in mono at 16 kHz.
	#[test]
	fn a_file_that_changes_format_keeps_its_speed() {
		let file = include_bytes!("testdata/changes-format.aac");
		let (seconds, pitch) = played("changes-format.aac", file, Duration::ZERO);
		assert!((1.2..1.6).contains(&seconds), "played for {seconds} s");
		assert!((390.0..480.0).contains(&pitch), "pitch {pitch} Hz");
	}

	#[test]
	fn refit_keeps_length_and_channels() {
		let format = |channels, rate| Format {
			channels: NonZeroU16::new(channels).unwrap(),
			sample_rate: NonZeroU32::new(rate).unwrap(),
		};
		let up = refit(vec![0.5; 160], format(1, 16_000), format(2, 48_000));
		assert_eq!(up.len(), 960);
		assert!(up.iter().all(|&s| s == 0.5));
		let down = refit([1.0, 0.0].repeat(480), format(2, 48_000), format(1, 16_000));
		assert_eq!(down.len(), 160);
		assert!(down.iter().all(|&s| s == 0.5));
	}
}
