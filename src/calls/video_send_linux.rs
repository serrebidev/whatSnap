//! Linux stub: video calls are off on Linux.
//! `start_video_send` keeps the Windows contract - it never fails
//! synchronously; the failure is reported once through
//! `UiCommand::CameraFailed` / `UiCommand::ScreenShareFailed` - so callers
//! in ui_commands/calls.rs need no platform branches, and the call itself
//! continues as audio-only.

use std::{
	io::Write,
	sync::{
		Arc, Mutex,
		atomic::{AtomicBool, Ordering},
	},
};

use crate::{calls::screen_capture::ShareTarget, platform::paths, ui::wake::UiCommandSender};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VideoSource {
	Camera,
	Screen(ShareTarget),
}

pub(crate) fn log_line(msg: &str) {
	let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
	let line = format!("[{}.{:03}] {}\n", now.as_secs(), now.subsec_millis(), msg);
	if let Ok(mut f) =
		std::fs::OpenOptions::new().create(true).append(true).open(paths::log_dir().join("call_video_send.log"))
	{
		let _ = f.write_all(line.as_bytes());
	}
}

/// No encoder thread exists on Linux, so there is nothing to retune; the
/// backend's feedback events (backend/events/calls.rs) still land here.
pub(crate) fn set_video_network_feedback(_loss_percent: u32, _relay_bitrate_bps: u64, _round_trip_ms: u32) {}

/// Nothing is ever sent on Linux, so there is no sending bitrate.
pub(crate) fn sending_bitrate() -> Option<u32> {
	None
}

pub(crate) fn set_peer_downlink(_bps: u64) {}

/// No encoder state exists on Linux, so there is nothing to forget.
pub(crate) fn reset_for_new_call() {}

pub struct CallVideoSendState {
	preferred_device: Arc<Mutex<Option<String>>>,
	force_keyframe: Arc<AtomicBool>,
}

impl CallVideoSendState {
	pub fn set_device(&self, name: Option<String>) {
		*self.preferred_device.lock().unwrap() = name;
	}

	pub fn request_keyframe(&self) {
		self.force_keyframe.store(true, Ordering::Relaxed);
	}
}

pub fn start_video_send(
	_target_port: u16,
	source: VideoSource,
	initial_device: Option<String>,
	ui_tx: UiCommandSender,
) -> CallVideoSendState {
	let reason = crate::i18n::tr("Video isn't available on Linux yet.").to_string();
	log_line(&format!("Video send not started on Linux ({source:?}): {reason}"));
	let _ = ui_tx.send(match source {
		VideoSource::Camera => crate::UiCommand::CameraFailed(reason),
		VideoSource::Screen(_) => crate::UiCommand::ScreenShareFailed(reason),
	});
	CallVideoSendState {
		preferred_device: Arc::new(Mutex::new(initial_device)),
		force_keyframe: Arc::new(AtomicBool::new(false)),
	}
}
