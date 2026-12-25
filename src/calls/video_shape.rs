//! How big our call video is and how many frames a second it has, by the
//! bitrate the connection carries. A small sharp picture beats a big one made
//! of blocks, and lets the bitrate go far lower before the picture stops being
//! worth sending. The steps are the server's `vid_rc_dyn` rules in the
//! voip_settings of a video call.

use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Shape {
	pub(crate) width: u32,
	pub(crate) height: u32,
	pub(crate) fps: u32,
}

/// The least bitrate a shape is used at, best shape first; the last one is
/// used below every other's.
type Step = (u32, Shape);

const fn step(min_bps: u32, width: u32, height: u32, fps: u32) -> Step {
	(min_bps, Shape { width, height, fps })
}

/// max_encode_width and max_fps for a camera. WhatsApp goes up to 1280 wide
/// from 1.2 Mbit/s, which our cap doesn't reach.
pub(crate) const CAMERA_STEPS: &[Step] = &[
	step(1_000_000, 960, 540, 20),
	step(750_000, 640, 360, 20),
	step(500_000, 640, 360, 15),
	step(300_000, 480, 270, 15),
	step(0, 320, 180, 15),
];

/// max_fps for a shared screen. The picture keeps its size: text has to stay
/// readable, and a still screen costs next to nothing.
pub(crate) const SCREEN_STEPS: &[Step] = &[
	step(900_000, 1280, 720, 12),
	step(400_000, 1280, 720, 6),
	step(250_000, 1280, 720, 4),
	step(100_000, 1280, 720, 2),
	step(0, 1280, 720, 1),
];

/// A step up waits this long after the last change: each one costs a keyframe.
const STEP_UP_WAIT: Duration = Duration::from_secs(5);

/// Follows the bitrate through the steps without flapping at their edges.
pub(crate) struct ShapePicker {
	steps: &'static [Step],
	current: usize,
	changed: Instant,
}

impl ShapePicker {
	pub(crate) fn new(steps: &'static [Step], bps: u32, now: Instant) -> Self {
		Self { steps, current: Self::step_for(steps, bps), changed: now }
	}

	fn step_for(steps: &[Step], bps: u32) -> usize {
		steps.iter().position(|(min, _)| bps >= *min).unwrap_or(steps.len() - 1)
	}

	pub(crate) fn shape(&self) -> Shape {
		self.steps[self.current].1
	}

	/// The new shape, if `bps` calls for one.
	pub(crate) fn follow(&mut self, bps: u32, now: Instant) -> Option<Shape> {
		let wanted = Self::step_for(self.steps, bps);
		let change = if wanted > self.current {
			bps < self.steps[self.current].0 / 10 * 9
		} else {
			wanted < self.current && now.duration_since(self.changed) >= STEP_UP_WAIT
		};
		if !change {
			return None;
		}
		self.current = wanted;
		self.changed = now;
		Some(self.shape())
	}
}

/// Leaves out camera frames above the wanted frame rate, by capture time in
/// 100 ns units.
#[derive(Default)]
pub(crate) struct FramePacer {
	next: Option<i64>,
}

impl FramePacer {
	/// Capture times wobble by a few milliseconds.
	const EARLY: i64 = 50_000;

	pub(crate) fn takes(&mut self, time: i64, fps: u32) -> bool {
		let interval = 10_000_000 / i64::from(fps.max(1));
		self.next = Some(match self.next {
			// More than a frame off either way: the camera is slower than
			// `fps`, or its clock jumped.
			Some(next) if (time - next).abs() <= interval + Self::EARLY => {
				if time + Self::EARLY < next {
					return false;
				}
				next + interval
			}
			_ => time + interval,
		});
		true
	}
}

/// Shrinks an NV12 picture, each new pixel the average of the area it covers.
/// Sizes are (width, height), even, and the new one is no bigger than the old.
pub(crate) fn shrink_nv12(src: &[u8], from: (u32, u32), out: &mut [u8], to: (u32, u32)) {
	let (from, to) = ((from.0 as usize, from.1 as usize), (to.0 as usize, to.1 as usize));
	let (luma, chroma) = src.split_at(from.0 * from.1);
	let (out_luma, out_chroma) = out.split_at_mut(to.0 * to.1);
	shrink_plane::<1>(luma, from, out_luma, to);
	shrink_plane::<2>(chroma, (from.0 / 2, from.1 / 2), out_chroma, (to.0 / 2, to.1 / 2));
}

/// One plane of `CHANNELS` interleaved bytes. Lengths are counted so that an
/// old pixel is as wide as the new width and a new pixel as wide as the old
/// one, which keeps every overlap a whole number; the weights of one new pixel
/// add up to `from.0 * from.1`.
fn shrink_plane<const CHANNELS: usize>(src: &[u8], from: (usize, usize), out: &mut [u8], to: (usize, usize)) {
	let total = (from.0 * from.1) as u32;
	let columns: Vec<(usize, Vec<u32>)> = (0..to.0)
		.map(|x| {
			let (start, end) = (x * from.0, (x + 1) * from.0);
			let first = start / to.0;
			let weights =
				(first..end.div_ceil(to.0)).map(|i| (end.min((i + 1) * to.0) - start.max(i * to.0)) as u32).collect();
			(first, weights)
		})
		.collect();
	let mut narrow = vec![0u32; to.0 * CHANNELS];
	let mut sums = vec![0u32; to.0 * CHANNELS];
	let mut out_rows = out.chunks_exact_mut(to.0 * CHANNELS).take(to.1);
	let mut row_end = from.1;
	for (y, line) in src.chunks_exact(from.0 * CHANNELS).take(from.1).enumerate() {
		for (pixel, (first, weights)) in narrow.chunks_exact_mut(CHANNELS).zip(&columns) {
			let mut sum = [0u32; CHANNELS];
			for (old, weight) in line[first * CHANNELS..].chunks_exact(CHANNELS).zip(weights) {
				for (sum, value) in sum.iter_mut().zip(old) {
					*sum += u32::from(*value) * weight;
				}
			}
			pixel.copy_from_slice(&sum);
		}
		let (top, bottom) = (y * to.1, (y + 1) * to.1);
		let mine = (bottom.min(row_end) - top) as u32;
		for (sum, value) in sums.iter_mut().zip(&narrow) {
			*sum += value * mine;
		}
		if bottom >= row_end {
			let Some(row) = out_rows.next() else { return };
			for (byte, sum) in row.iter_mut().zip(&sums) {
				*byte = ((sum + total / 2) / total) as u8;
			}
			let rest = (bottom - row_end) as u32;
			for (sum, value) in sums.iter_mut().zip(&narrow) {
				*sum = value * rest;
			}
			row_end += from.1;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_shape_follows_the_bitrate_without_flapping() {
		let start = Instant::now();
		let mut picker = ShapePicker::new(CAMERA_STEPS, 1_020_000, start);
		assert_eq!(picker.shape().width, 960);
		assert_eq!(picker.follow(950_000, start), None, "a little under the edge stays");
		assert_eq!(picker.follow(400_000, start).unwrap().width, 480, "a real drop goes straight down");
		assert_eq!(picker.follow(100_000, start).unwrap(), Shape { width: 320, height: 180, fps: 15 });
		assert_eq!(picker.follow(600_000, start + Duration::from_secs(2)), None, "up only after a wait");
		assert_eq!(
			picker.follow(600_000, start + Duration::from_secs(6)),
			Some(Shape { width: 640, height: 360, fps: 15 })
		);
		assert_eq!(picker.follow(600_000, start + Duration::from_secs(20)), None);
	}

	#[test]
	fn frames_are_left_out_evenly() {
		let taken = |source_100ns: i64, fps: u32| {
			let mut pacer = FramePacer::default();
			(0..10_000_000 / source_100ns * 3).filter(|i| pacer.takes(i * source_100ns, fps)).count()
		};
		assert_eq!(taken(333_333, 15), 45, "30 to 15");
		assert_eq!(taken(333_333, 20), 60, "30 to 20");
		assert_eq!(taken(1_000_000, 20), 30, "a slow camera keeps every frame");
		let mut pacer = FramePacer::default();
		assert!(pacer.takes(50_000_000, 15));
		assert!(pacer.takes(0, 15), "a clock that jumped back doesn't freeze the picture");
	}

	#[test]
	fn shrinking_averages_the_area() {
		// 4x4 to 2x2 luma, and the one chroma pair of each half.
		let src =
			[0, 10, 100, 100, 20, 30, 100, 100, 50, 50, 0, 0, 50, 50, 0, 200, 10, 200, 20, 100, 30, 200, 40, 100u8];
		let mut out = [0u8; 6];
		shrink_nv12(&src, (4, 4), &mut out, (2, 2));
		assert_eq!(out, [15, 100, 50, 50, 25, 150]);
	}

	#[test]
	fn every_step_shrinks_a_flat_picture_to_itself() {
		let mut src = vec![200u8; 1280 * 720];
		src.extend([90u8, 240].repeat(1280 * 720 / 4));
		for (_, shape) in CAMERA_STEPS {
			let luma = (shape.width * shape.height) as usize;
			let mut out = vec![0u8; luma * 3 / 2];
			shrink_nv12(&src, (1280, 720), &mut out, (shape.width, shape.height));
			assert!(out[..luma].iter().all(|&y| y == 200), "{shape:?} luma");
			assert!(out[luma..].chunks(2).all(|c| c == [90, 240]), "{shape:?} chroma");
		}
	}
}
