use std::{
	io::Write,
	net::TcpStream,
	sync::{
		Arc, Mutex,
		atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering},
	},
	time::{Duration, Instant},
};

use windows::{
	Win32::{
		Media::MediaFoundation::{
			CODECAPI_AVEncCommonMeanBitRate, CODECAPI_AVEncCommonRateControlMode, CODECAPI_AVEncMPVGOPSize,
			CODECAPI_AVEncVideoForceKeyFrame, CODECAPI_AVLowLatencyMode, ICodecAPI, IMFMediaType, IMFSample,
			IMFSourceReader, IMFTransform, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK,
			MF_E_TRANSFORM_NEED_MORE_INPUT, MF_MT_AVG_BITRATE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE,
			MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE, MF_MT_MPEG2_PROFILE, MF_MT_SUBTYPE,
			MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING,
			MF_SOURCE_READER_FIRST_VIDEO_STREAM, MF_SOURCE_READERF_ENDOFSTREAM, MFCreateAttributes, MFCreateMediaType,
			MFCreateMemoryBuffer, MFCreateSample, MFCreateSourceReaderFromMediaSource, MFMediaType_Video,
			MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, MFT_MESSAGE_NOTIFY_END_OF_STREAM, MFT_MESSAGE_NOTIFY_END_STREAMING,
			MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_OUTPUT_DATA_BUFFER, MFVideoFormat_H264, MFVideoFormat_NV12,
			MFVideoInterlace_Progressive, eAVEncCommonRateControlMode_CBR, eAVEncH264VProfile_Base,
		},
		System::{
			Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize},
			Variant::VARIANT,
		},
	},
	core::{GUID, Interface},
};

use crate::{
	calls::{
		screen_capture::{self, ScreenCapture, ShareTarget},
		video_devices,
		video_shape::{self, FramePacer, Shape, ShapePicker},
	},
	media::foundation,
	platform::paths,
	ui::wake::UiCommandSender,
};

/// What the source is captured at. The picture sent can be smaller and have
/// fewer frames, by the bitrate: see calls/video_shape.rs.
const CAPTURE_WIDTH: u32 = 1280;
const CAPTURE_HEIGHT: u32 = 720;
const CAMERA_FPS: u32 = 30;
/// WhatsApp's own video cap: the server's voip_settings for a video call carry
/// vid_rc.max_target_bitrate 1020000.
const TARGET_BITRATE: u32 = 1_020_000;
/// A keyframe every 60 frames, the same voip_settings' vid_rc.key_frame_interval,
/// so a receiver that lost a reference recovers within seconds even without
/// asking.
const KEY_FRAME_INTERVAL: u32 = 60;
/// A shared screen is mostly still and compresses well; WhatsApp's engine caps
/// its screen-share bitrate below the camera's too ("[SS] tx applied screen
/// share cap").
const SCREEN_BITRATE: u32 = 1_000_000;
/// The least the bitrate is turned down to: vid_rc.minbwe in the same
/// voip_settings. The picture shrinks on the way there.
const MIN_BITRATE: u32 = 35_000;

/// The bitrate the encoder should run at now, and the most it may for the
/// source being sent. The backend's network feedback moves the first (see
/// `set_video_network_feedback`); the encoder thread applies it between frames.
static VIDEO_TARGET_BPS: AtomicU32 = AtomicU32::new(TARGET_BITRATE);
static VIDEO_CAP_BPS: AtomicU32 = AtomicU32::new(TARGET_BITRATE);
/// What the other side said its downlink carries in this call, 0 while unknown.
static PEER_DOWNLINK_BPS: AtomicU32 = AtomicU32::new(0);
/// How many sources are being sent now.
static SENDING: AtomicUsize = AtomicUsize::new(0);

/// The bitrate our video runs at, while there is any.
pub(crate) fn sending_bitrate() -> Option<u32> {
	(SENDING.load(Ordering::Relaxed) > 0).then(|| VIDEO_TARGET_BPS.load(Ordering::Relaxed))
}

/// Counts an open session in `SENDING`.
struct SendingGuard;

impl SendingGuard {
	fn new() -> Self {
		SENDING.fetch_add(1, Ordering::Relaxed);
		Self
	}
}

impl Drop for SendingGuard {
	fn drop(&mut self) {
		SENDING.fetch_sub(1, Ordering::Relaxed);
	}
}

/// With a round trip under this, clean reports raise the bitrate faster
/// (vid_rc_dyn: sender_inc_ratio 20 for an rtt under 200) until it is near the
/// cap (tgt_br_div_by_ceiling 0.8).
const FAST_RISE_ROUND_TRIP_MS: u32 = 200;
const FAST_RISE_CAP_SHARE: f64 = 0.8;

/// What the peer's reports and the relay's estimate say about our video,
/// folded into the target bitrate the way a congestion controller does: cut
/// hard on heavy loss, a little on some, creep back up while it is clean, and
/// never above what the relay says the uplink carries. WhatsApp's own engine
/// runs a full bandwidth estimator here; a fixed 1.5 Mbit/s stream on a
/// connection that cannot carry it loses video and the audio beside it.
/// `round_trip_ms` is 0 while unknown.
pub(crate) fn set_video_network_feedback(loss_percent: u32, relay_bitrate_bps: u64, round_trip_ms: u32) {
	let cap = VIDEO_CAP_BPS.load(Ordering::Relaxed);
	let current = VIDEO_TARGET_BPS.load(Ordering::Relaxed) as f64;
	let mut next = match loss_percent {
		l if l > 10 => current * 0.7,
		l if l > 3 => current * 0.9,
		l if l < 2
			&& (1..FAST_RISE_ROUND_TRIP_MS).contains(&round_trip_ms)
			&& current < f64::from(cap) * FAST_RISE_CAP_SHARE =>
		{
			current * 1.2
		}
		l if l < 2 => current * 1.08,
		_ => current,
	};
	if relay_bitrate_bps > 0 {
		next = next.min(relay_bitrate_bps as f64 * 0.9);
	}
	let next = (next as u32).clamp(MIN_BITRATE, cap.max(MIN_BITRATE));
	if next != current as u32 {
		VIDEO_TARGET_BPS.store(next, Ordering::Relaxed);
		log_line(&format!(
			"Video bitrate {} -> {} kbit/s (peer reports {loss_percent}% lost, relay estimate {} kbit/s)",
			current as u32 / 1000,
			next / 1000,
			relay_bitrate_bps / 1000
		));
	}
}

/// Share of the peer's reported downlink our video may start at, leaving room
/// for the call's audio and the other side's own traffic.
const PEER_DOWNLINK_SHARE: f64 = 0.8;

/// The peer said how much its downlink carries (`<te dl_bw>`, sent when its
/// video starts). WhatsApp's sender starts its estimate there instead of at
/// its cap; a tester's calls started at 1 Mbit/s toward a phone that
/// reported 330 kbit/s, and the first seconds lost a fifth of the video.
/// Clean reports raise it again from there.
pub(crate) fn set_peer_downlink(bps: u64) {
	if bps == 0 {
		return;
	}
	PEER_DOWNLINK_BPS.store(bps.min(u32::MAX as u64) as u32, Ordering::Relaxed);
	let current = VIDEO_TARGET_BPS.load(Ordering::Relaxed);
	let next = downlink_ceiling(current).unwrap_or(current);
	if next != current {
		VIDEO_TARGET_BPS.store(next, Ordering::Relaxed);
		log_line(&format!(
			"Video bitrate {} -> {} kbit/s (the other side's downlink is {} kbit/s)",
			current / 1000,
			next / 1000,
			bps / 1000
		));
	}
}

/// `bps` held under what the other side's downlink takes, once it is known.
fn downlink_ceiling(bps: u32) -> Option<u32> {
	let downlink = PEER_DOWNLINK_BPS.load(Ordering::Relaxed);
	(downlink > 0).then(|| ((downlink as f64 * PEER_DOWNLINK_SHARE) as u32).clamp(MIN_BITRATE, bps.max(MIN_BITRATE)))
}

/// Where a source with this cap starts. The downlink counts here too: it is
/// said when the other side's camera comes on, often before ours does. A second
/// source, or one opened again, goes on from what the network took so far.
fn start_bitrate(cap: u32, resumed: bool) -> u32 {
	let bps = if resumed { VIDEO_TARGET_BPS.load(Ordering::Relaxed).min(cap) } else { cap };
	downlink_ceiling(bps).unwrap_or(bps)
}

/// Forgets the last call's network.
pub(crate) fn reset_for_new_call() {
	PEER_DOWNLINK_BPS.store(0, Ordering::Relaxed);
}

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

/// Translated by `i18n::translate_backend_message`.
pub const CAMERA_BLOCKED: &str = "Windows is blocking the camera. In Windows Settings, open Privacy & security, Camera, and turn on camera access and \"Let desktop apps access your camera\".";

pub struct CallVideoSendState {
	stop: Arc<AtomicBool>,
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

impl Drop for CallVideoSendState {
	fn drop(&mut self) {
		self.stop.store(true, Ordering::Relaxed);
	}
}

/// Starts the capture/encode/send thread. Never fails synchronously: if the
/// very first attempt to open the source fails outright (no camera present,
/// permission denied, etc), the thread reports it once via
/// `UiCommand::CameraFailed` (or `ScreenShareFailed`) and exits without
/// retrying - there's nothing to recover into. `initial_device` only matters
/// for a camera. A camera that opens fine and is later lost (unplugged) does
/// retry, the same way `calls/audio.rs` recovers from a lost audio device.
pub fn start_video_send(
	target_port: u16,
	source: VideoSource,
	initial_device: Option<String>,
	ui_tx: UiCommandSender,
) -> CallVideoSendState {
	let stop = Arc::new(AtomicBool::new(false));
	let preferred_device = Arc::new(Mutex::new(initial_device));
	let force_reopen = Arc::new(AtomicBool::new(false));
	let force_keyframe = Arc::new(AtomicBool::new(false));

	let thread_stop = Arc::clone(&stop);
	let thread_preferred = Arc::clone(&preferred_device);
	let thread_force_reopen = Arc::clone(&force_reopen);
	let thread_force_keyframe = Arc::clone(&force_keyframe);

	let spawned = std::thread::Builder::new().name("video send".into()).spawn(move || {
		run(target_port, source, thread_stop, thread_preferred, thread_force_reopen, thread_force_keyframe, ui_tx);
	});
	if let Err(e) = spawned {
		log_line(&format!("Couldn't start the video send thread: {e}"));
	}

	CallVideoSendState { stop, preferred_device, force_keyframe }
}

fn run(
	target_port: u16,
	source: VideoSource,
	stop: Arc<AtomicBool>,
	preferred_device: Arc<Mutex<Option<String>>>,
	force_reopen: Arc<AtomicBool>,
	force_keyframe: Arc<AtomicBool>,
	ui_tx: UiCommandSender,
) {
	unsafe {
		let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
	}
	foundation::ensure_started();

	let mut ever_opened = false;
	while !stop.load(Ordering::Relaxed) {
		let device_name = preferred_device.lock().unwrap().clone();
		force_reopen.store(false, Ordering::Relaxed);

		if let VideoSource::Screen(target) = source {
			log_line(&format!("Opening screen share session for {target:?}"));
		}
		match open_session(target_port, source, device_name.as_deref(), ever_opened) {
			Ok(mut session) => {
				if matches!(source, VideoSource::Screen(_)) {
					log_line("Screen share session open");
				}
				if !ever_opened && matches!(source, VideoSource::Camera) && !stop.load(Ordering::Relaxed) {
					let _ = ui_tx.send(crate::UiCommand::CameraStarted);
				}
				ever_opened = true;
				encode_loop(&mut session, &stop, &preferred_device, &force_reopen, &force_keyframe, &mut |black| {
					let _ = ui_tx.send(crate::UiCommand::ScreenShareBlack(black));
				});
				shutdown_session(&session);
				if let Capture::Screen(screen) = &session.capture
					&& screen.target_gone()
					&& !stop.load(Ordering::Relaxed)
				{
					let _ = ui_tx.send(crate::UiCommand::ScreenShareFailed("the window was closed".to_string()));
					break;
				}
			}
			Err(e) => {
				log_line(&format!("Failed to open {source:?} session: {e}"));
				if !ever_opened || matches!(source, VideoSource::Screen(ShareTarget::Window(_))) {
					let _ = ui_tx.send(match source {
						VideoSource::Camera => crate::UiCommand::CameraFailed(camera_error_text(&e.to_string())),
						VideoSource::Screen(_) => crate::UiCommand::ScreenShareFailed(e.to_string()),
					});
					break;
				}
			}
		}

		if !stop.load(Ordering::Relaxed) {
			std::thread::sleep(Duration::from_millis(500));
		}
	}

	unsafe {
		CoUninitialize();
	}
}

const E_ACCESSDENIED_TEXT: &str = "0x80070005";

/// What to tell the user about a camera that wouldn't open. Windows says only
/// "Access is denied" when its camera privacy switch is off.
fn camera_error_text(error: &str) -> String {
	if error.contains(E_ACCESSDENIED_TEXT) { CAMERA_BLOCKED.to_string() } else { error.to_string() }
}

struct Session {
	capture: Capture,
	output: Output,
	_sending: SendingGuard,
}

enum Capture {
	Camera { reader: IMFSourceReader, opened_symbolic_link: String },
	Screen(ScreenCapture),
}

struct Output {
	encoder: IMFTransform,
	shape: ShapePicker,
	codec_api: ICodecAPI,
	tcp: TcpStream,
	/// The bitrate last handed to the encoder.
	applied_bps: u32,
	clock: FrameClock,
}

/// The longest real gap between two frames taken as is; past it (a clock jump)
/// the frame's stated duration is used.
const MAX_FRAME_GAP_100NS: i64 = 50_000_000;

/// How far each frame moves the call's video clock (the RTP timestamp, in the
/// backend): the real time between captured frames. A camera stays on its 30
/// fps format while it delivers fewer frames in dim light, and its samples keep
/// saying 33 ms each; a tester's webcam gave 10 frames a second all call while
/// the timestamps claimed 30, so the other side saw a stream running at a
/// third of real time, and its player lagged and stuttered trying to follow.
#[derive(Default)]
struct FrameClock {
	last: Option<i64>,
	/// What the whole milliseconds sent so far left out, in 100 ns.
	carry: i64,
}

impl FrameClock {
	/// `time` is the frame's capture time and `stated` its own duration, both
	/// in 100 ns; returns the milliseconds to send with it.
	fn duration_ms(&mut self, time: Option<i64>, stated: i64) -> u32 {
		let spacing = match (time, self.last) {
			(Some(now), Some(previous)) if now > previous && now - previous <= MAX_FRAME_GAP_100NS => now - previous,
			_ => stated.max(0),
		};
		if time.is_some() {
			self.last = time;
		}
		let total = spacing + self.carry;
		self.carry = total % 10_000;
		(total / 10_000) as u32
	}
}

fn pack(high: u32, low: u32) -> u64 {
	foundation::pack_u64(high, low)
}

unsafe fn activate_camera_source(
	symbolic_link: &str,
) -> crate::error::Result<windows::Win32::Media::MediaFoundation::IMFMediaSource> {
	unsafe {
		let activates = video_devices::enum_video_capture_activates()?;
		if activates.is_empty() {
			crate::error::bail!("no cameras available");
		}
		let found = activates.into_iter().find(|activate| {
			video_devices::read_allocated_string(activate, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK)
				.is_some_and(|link| link == symbolic_link)
		});

		let Some(activate) = found else {
			crate::error::bail!("camera is no longer available");
		};
		Ok(activate.ActivateObject::<windows::Win32::Media::MediaFoundation::IMFMediaSource>()?)
	}
}

fn build_video_type(
	subtype: &GUID,
	shape: Shape,
	extra: impl FnOnce(&IMFMediaType) -> crate::error::Result<()>,
) -> crate::error::Result<IMFMediaType> {
	unsafe {
		let mt = MFCreateMediaType()?;
		mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
		mt.SetGUID(&MF_MT_SUBTYPE, subtype)?;
		mt.SetUINT64(&MF_MT_FRAME_SIZE, pack(shape.width, shape.height))?;
		mt.SetUINT64(&MF_MT_FRAME_RATE, pack(shape.fps, 1))?;
		mt.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
		extra(&mt)?;
		Ok(mt)
	}
}

/// `again`: the source was open before (its device changed or failed).
fn open_session(
	target_port: u16,
	source: VideoSource,
	device_name: Option<&str>,
	again: bool,
) -> crate::error::Result<Session> {
	let capture = match source {
		VideoSource::Camera => open_camera(device_name)?,
		VideoSource::Screen(target) => Capture::Screen(ScreenCapture::new(target, CAPTURE_WIDTH, CAPTURE_HEIGHT)?),
	};
	let (steps, cap) = match source {
		VideoSource::Camera => (video_shape::CAMERA_STEPS, TARGET_BITRATE),
		VideoSource::Screen(_) => (video_shape::SCREEN_STEPS, SCREEN_BITRATE),
	};
	let start = start_bitrate(cap, again || SENDING.load(Ordering::Relaxed) > 0);
	// Feedback takes it from there.
	VIDEO_CAP_BPS.store(cap, Ordering::Relaxed);
	VIDEO_TARGET_BPS.store(start, Ordering::Relaxed);
	let shape = ShapePicker::new(steps, start, Instant::now());
	Ok(Session { capture, output: open_output(target_port, shape, start)?, _sending: SendingGuard::new() })
}

fn open_camera(device_name: Option<&str>) -> crate::error::Result<Capture> {
	let Some(symbolic_link) = video_devices::resolve_camera_symbolic_link(device_name) else {
		crate::error::bail!("no camera available");
	};

	// The plain reader takes only a size the camera itself has. A camera
	// without 1280x720 (many old webcams stop at 640x480) needs the reader that
	// also scales.
	let reader = open_camera_reader(&symbolic_link, &MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING).or_else(|e| {
		log_line(&format!("The camera doesn't give {CAPTURE_WIDTH}x{CAPTURE_HEIGHT} itself ({e}); scaling it"));
		open_camera_reader(&symbolic_link, &MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING)
	})?;
	Ok(Capture::Camera { reader, opened_symbolic_link: symbolic_link })
}

/// A reader giving the camera's picture as NV12 at the capture size, with the
/// `processing` attribute on.
fn open_camera_reader(symbolic_link: &str, processing: &GUID) -> crate::error::Result<IMFSourceReader> {
	unsafe {
		let source = activate_camera_source(symbolic_link)?;

		let mut reader_attrs: Option<windows::Win32::Media::MediaFoundation::IMFAttributes> = None;
		MFCreateAttributes(&mut reader_attrs, 1)?;
		let reader_attrs =
			reader_attrs.ok_or_else(|| crate::error::err!("MFCreateAttributes returned no attributes"))?;
		reader_attrs.SetUINT32(processing, 1)?;
		let reader = MFCreateSourceReaderFromMediaSource(&source, &reader_attrs)?;

		let captured = Shape { width: CAPTURE_WIDTH, height: CAPTURE_HEIGHT, fps: CAMERA_FPS };
		let capture_type = build_video_type(&MFVideoFormat_NV12, captured, |_| Ok(()))?;
		reader.SetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32, None, &capture_type)?;

		Ok(reader)
	}
}

fn open_output(target_port: u16, shape: ShapePicker, bitrate: u32) -> crate::error::Result<Output> {
	let (encoder, codec_api) = open_encoder(shape.shape(), bitrate)?;
	let tcp = connect_with_retry(target_port)?;
	Ok(Output { encoder, shape, codec_api, tcp, applied_bps: bitrate, clock: FrameClock::default() })
}

fn open_encoder(shape: Shape, bitrate: u32) -> crate::error::Result<(IMFTransform, ICodecAPI)> {
	unsafe {
		let encoder: IMFTransform =
			CoCreateInstance(&windows::Win32::Media::MediaFoundation::CLSID_MSH264EncoderMFT, None, CLSCTX_ALL)?;

		let output_type = build_video_type(&MFVideoFormat_H264, shape, |mt| {
			mt.SetUINT32(&MF_MT_AVG_BITRATE, bitrate)?;
			mt.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Base.0 as u32)?;
			Ok(())
		})?;
		encoder.SetOutputType(0, &output_type, 0)?;

		let input_type = build_video_type(&MFVideoFormat_NV12, shape, |_| Ok(()))?;
		encoder.SetInputType(0, &input_type, 0)?;

		let codec_api: ICodecAPI = encoder.cast()?;
		let _ = codec_api
			.SetValue(&CODECAPI_AVEncCommonRateControlMode, &VARIANT::from(eAVEncCommonRateControlMode_CBR.0 as u32));
		let _ = codec_api.SetValue(&CODECAPI_AVEncCommonMeanBitRate, &VARIANT::from(bitrate));
		let _ = codec_api.SetValue(&CODECAPI_AVEncMPVGOPSize, &VARIANT::from(KEY_FRAME_INTERVAL));
		if shape.fps < LOW_LATENCY_UNDER_FPS {
			let _ = codec_api.SetValue(&CODECAPI_AVLowLatencyMode, &VARIANT::from(true));
		}

		encoder.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
		encoder.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)?;

		Ok((encoder, codec_api))
	}
}

fn connect_with_retry(target_port: u16) -> crate::error::Result<TcpStream> {
	let mut last_err = None;
	for attempt in 0..5 {
		match TcpStream::connect(("127.0.0.1", target_port)) {
			Ok(stream) => {
				let _ = stream.set_nodelay(true);
				return Ok(stream);
			}
			Err(e) => {
				last_err = Some(e);
				if attempt < 4 {
					std::thread::sleep(Duration::from_millis(200));
				}
			}
		}
	}
	Err(last_err.unwrap().into())
}

fn shutdown_session(session: &Session) {
	stop_encoder(&session.output.encoder);
}

fn stop_encoder(encoder: &IMFTransform) {
	unsafe {
		let _ = encoder.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
		let _ = encoder.ProcessMessage(MFT_MESSAGE_NOTIFY_END_STREAMING, 0);
	}
}

/// Changes the picture's size and frame rate if the bitrate calls for it. The
/// encoder can't change size on the way, so a new one takes over; its first
/// frame is a keyframe with the new size in it.
fn follow_bitrate(output: &mut Output) -> crate::error::Result<()> {
	let target = VIDEO_TARGET_BPS.load(Ordering::Relaxed);
	let Some(shape) = output.shape.follow(target, Instant::now()) else { return Ok(()) };
	let (encoder, codec_api) = open_encoder(shape, target)?;
	stop_encoder(&output.encoder);
	output.encoder = encoder;
	output.codec_api = codec_api;
	output.applied_bps = target;
	log_line(&format!(
		"Video is now {}x{}, {} frames a second ({} kbit/s)",
		shape.width,
		shape.height,
		shape.fps,
		target / 1000
	));
	Ok(())
}

fn encode_loop(
	session: &mut Session,
	stop: &Arc<AtomicBool>,
	preferred_device: &Arc<Mutex<Option<String>>>,
	force_reopen: &Arc<AtomicBool>,
	force_keyframe: &Arc<AtomicBool>,
	on_black_screen: &mut dyn FnMut(bool),
) {
	let Session { capture, output, .. } = session;
	match capture {
		Capture::Camera { reader, opened_symbolic_link } => {
			camera_loop(reader, opened_symbolic_link, output, stop, preferred_device, force_reopen, force_keyframe);
		}
		Capture::Screen(screen) => screen_loop(screen, output, stop, force_keyframe, on_black_screen),
	}
}

fn camera_loop(
	reader: &IMFSourceReader,
	opened_symbolic_link: &str,
	output: &mut Output,
	stop: &Arc<AtomicBool>,
	preferred_device: &Arc<Mutex<Option<String>>>,
	force_reopen: &Arc<AtomicBool>,
	force_keyframe: &Arc<AtomicBool>,
) {
	let mut last_drift_check = Instant::now();
	let mut pacer = FramePacer::default();

	loop {
		if stop.load(Ordering::Relaxed) || force_reopen.load(Ordering::Relaxed) {
			return;
		}

		if last_drift_check.elapsed() >= Duration::from_secs(3) {
			last_drift_check = Instant::now();
			let is_default = preferred_device.lock().unwrap().is_none();
			if is_default
				&& let Some(current_default) = video_devices::resolve_camera_symbolic_link(None)
				&& current_default != opened_symbolic_link
			{
				return;
			}
		}

		{
			let current_pref = preferred_device.lock().unwrap().clone();
			let device_matches = match &current_pref {
				Some(name) => {
					video_devices::resolve_camera_symbolic_link(Some(name)).as_deref() == Some(opened_symbolic_link)
				}
				None => true,
			};
			if !device_matches {
				return;
			}
		}

		let mut stream_index = 0u32;
		let mut flags = 0u32;
		let mut timestamp = 0i64;
		let mut sample: Option<IMFSample> = None;
		let read_result = unsafe {
			reader.ReadSample(
				MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32,
				0,
				Some(&mut stream_index),
				Some(&mut flags),
				Some(&mut timestamp),
				Some(&mut sample),
			)
		};
		if let Err(e) = read_result {
			log_line(&format!("ReadSample error (reopening): {e}"));
			return;
		}
		if flags & (MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0 {
			log_line("Camera source reported end of stream (reopening)");
			return;
		}
		let Some(captured) = sample else { continue };

		let encoded = follow_bitrate(output).and_then(|()| {
			let shape = output.shape.shape();
			if unsafe { captured.GetSampleTime() }.is_ok_and(|time| !pacer.takes(time, shape.fps)) {
				return Ok(());
			}
			encode(output, &shrink_sample(&captured, shape)?, force_keyframe)
		});
		if let Err(e) = encoded {
			log_line(&format!("Encoder error (reopening): {e}"));
			return;
		}
	}
}

/// The camera frame at the size it is sent at.
fn shrink_sample(captured: &IMFSample, shape: Shape) -> crate::error::Result<IMFSample> {
	if (shape.width, shape.height) == (CAPTURE_WIDTH, CAPTURE_HEIGHT) {
		return Ok(captured.clone());
	}
	let out_len = shape.width * shape.height * 3 / 2;
	unsafe {
		let buffer = captured.ConvertToContiguousBuffer()?;
		let small = MFCreateMemoryBuffer(out_len)?;
		let (mut from, mut from_len) = (std::ptr::null_mut(), 0u32);
		let mut to = std::ptr::null_mut();
		buffer.Lock(&mut from, None, Some(&mut from_len))?;
		let whole = from_len >= CAPTURE_WIDTH * CAPTURE_HEIGHT * 3 / 2;
		let locked = small.Lock(&mut to, None, None);
		if whole && locked.is_ok() {
			video_shape::shrink_nv12(
				std::slice::from_raw_parts(from, from_len as usize),
				(CAPTURE_WIDTH, CAPTURE_HEIGHT),
				std::slice::from_raw_parts_mut(to, out_len as usize),
				(shape.width, shape.height),
			);
		}
		if locked.is_ok() {
			let _ = small.Unlock();
		}
		let _ = buffer.Unlock();
		locked?;
		if !whole {
			crate::error::bail!("the camera gave a frame of {from_len} bytes");
		}
		small.SetCurrentLength(out_len)?;
		let sample = MFCreateSample()?;
		sample.AddBuffer(&small)?;
		if let Ok(time) = captured.GetSampleTime() {
			sample.SetSampleTime(time)?;
		}
		if let Ok(duration) = captured.GetSampleDuration() {
			sample.SetSampleDuration(duration)?;
		}
		Ok(sample)
	}
}

/// How long the shared screen has to be black before the user is told.
const BLACK_REPORT_AFTER: Duration = Duration::from_secs(2);

/// The longest a screen share waits between two looks at whether it was
/// stopped or its frame rate changed.
const SCREEN_NAP: Duration = Duration::from_millis(100);

/// The encoder may hold a few frames back, which on a share with only a few
/// frames a second would show the screen seconds late.
const LOW_LATENCY_UNDER_FPS: u32 = 12;

fn screen_loop(
	screen: &mut ScreenCapture,
	output: &mut Output,
	stop: &Arc<AtomicBool>,
	force_keyframe: &Arc<AtomicBool>,
	on_black_screen: &mut dyn FnMut(bool),
) {
	let frame_bytes = (CAPTURE_WIDTH * CAPTURE_HEIGHT * 3 / 2) as usize;
	let started = Instant::now();
	let mut last_frame: Option<Instant> = None;
	let mut grab_failing = false;
	let mut black_since: Option<Instant> = None;
	let mut reported_black = false;
	let mut sent_one = false;

	while !stop.load(Ordering::Relaxed) {
		if let Err(e) = follow_bitrate(output) {
			log_line(&format!("Encoder error (reopening): {e}"));
			return;
		}
		let frame_interval = Duration::from_secs(1) / output.shape.shape().fps;
		// Someone who just joined, or lost the picture, doesn't wait for the
		// next frame of a slow share.
		let due = if force_keyframe.load(Ordering::Relaxed) { frame_interval.min(SCREEN_NAP) } else { frame_interval };
		let wait = last_frame.map_or(Duration::ZERO, |last| due.saturating_sub(last.elapsed()));
		if !wait.is_zero() {
			std::thread::sleep(wait.min(SCREEN_NAP));
			continue;
		}
		// The frame rate is kept to on average, but frames are never queued up
		// to catch up after a slow one.
		let now = Instant::now();
		last_frame = Some(match last_frame {
			Some(last) if now.duration_since(last) < frame_interval * 2 => (last + frame_interval).min(now),
			_ => now,
		});

		if !sent_one {
			log_line("Grabbing the first screen frame");
		}
		let sample = match screen_sample(screen, frame_bytes) {
			Ok((sample, black)) => {
				grab_failing = false;
				black_since = if black { black_since.or(Some(now)) } else { None };
				if black_since.is_some_and(|since| since.elapsed() >= BLACK_REPORT_AFTER) && !reported_black {
					reported_black = true;
					on_black_screen(true);
				} else if !black && reported_black {
					reported_black = false;
					on_black_screen(false);
				}
				sample
			}
			Err(e) => {
				if screen.target_gone() {
					return;
				}
				if !grab_failing {
					log_line(&format!("Screen grab failed (holding the last picture): {e}"));
					grab_failing = true;
				}
				continue;
			}
		};
		if !sent_one {
			log_line("First screen frame grabbed, encoding it");
		}
		let stamped = unsafe {
			sample
				.SetSampleTime(started.elapsed().as_nanos() as i64 / 100)
				.and_then(|_| sample.SetSampleDuration(frame_interval.as_nanos() as i64 / 100))
		};
		if let Err(e) = stamped.map_err(crate::error::Error::from).and_then(|_| encode(output, &sample, force_keyframe))
		{
			log_line(&format!("Encoder error (reopening): {e}"));
			return;
		}
		if !sent_one {
			sent_one = true;
			log_line("First screen frame encoded");
		}
	}
}

fn screen_sample(screen: &mut ScreenCapture, frame_bytes: usize) -> crate::error::Result<(IMFSample, bool)> {
	unsafe {
		let buffer = MFCreateMemoryBuffer(frame_bytes as u32)?;
		let mut ptr: *mut u8 = std::ptr::null_mut();
		buffer.Lock(&mut ptr, None, None)?;
		let frame = std::slice::from_raw_parts_mut(ptr, frame_bytes);
		let grabbed = screen.grab_nv12(frame);
		let black = grabbed.is_ok() && screen_capture::is_black(frame, CAPTURE_WIDTH as usize, CAPTURE_HEIGHT as usize);
		let _ = buffer.Unlock();
		grabbed?;
		buffer.SetCurrentLength(frame_bytes as u32)?;
		let sample = MFCreateSample()?;
		sample.AddBuffer(&buffer)?;
		Ok((sample, black))
	}
}

fn encode(output: &mut Output, captured: &IMFSample, force_keyframe: &Arc<AtomicBool>) -> crate::error::Result<()> {
	let target = VIDEO_TARGET_BPS.load(Ordering::Relaxed);
	if target != output.applied_bps {
		// The Microsoft H.264 encoder takes a new mean bitrate mid-stream.
		if unsafe { output.codec_api.SetValue(&CODECAPI_AVEncCommonMeanBitRate, &VARIANT::from(target)) }.is_ok() {
			output.applied_bps = target;
		}
	}
	if force_keyframe.swap(false, Ordering::Relaxed) {
		let _ = unsafe { output.codec_api.SetValue(&CODECAPI_AVEncVideoForceKeyFrame, &VARIANT::from(true)) };
	}
	unsafe { output.encoder.ProcessInput(0, captured, 0)? };
	drain_encoder_output(output)
}

fn drain_encoder_output(output: &mut Output) -> crate::error::Result<()> {
	loop {
		let stream_info = unsafe { output.encoder.GetOutputStreamInfo(0)? };
		let out_sample = unsafe { MFCreateSample()? };
		let buffer = unsafe { MFCreateMemoryBuffer(stream_info.cbSize.max(1 << 20))? };
		unsafe { out_sample.AddBuffer(&buffer)? };

		let mut data = [MFT_OUTPUT_DATA_BUFFER {
			dwStreamID: 0,
			pSample: core::mem::ManuallyDrop::new(Some(out_sample)),
			dwStatus: 0,
			pEvents: core::mem::ManuallyDrop::new(None),
		}];
		let mut status = 0u32;
		let process_result = unsafe { output.encoder.ProcessOutput(0, &mut data, &mut status) };
		let produced = unsafe { core::mem::ManuallyDrop::take(&mut data[0].pSample) };
		let _events = unsafe { core::mem::ManuallyDrop::take(&mut data[0].pEvents) };

		match process_result {
			Ok(()) => {
				if let Some(produced) = produced {
					send_sample(output, &produced)?;
				}
			}
			Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(()),
			Err(e) => return Err(e.into()),
		}
	}
}

fn send_sample(output: &mut Output, sample: &IMFSample) -> crate::error::Result<()> {
	unsafe {
		let buffer = sample.ConvertToContiguousBuffer()?;
		let mut ptr: *mut u8 = std::ptr::null_mut();
		let mut len: u32 = 0;
		buffer.Lock(&mut ptr, None, Some(&mut len))?;
		let stated = sample.GetSampleDuration().unwrap_or(0).max(0);
		let duration_ms = output.clock.duration_ms(sample.GetSampleTime().ok(), stated);

		let mut header = [0u8; 8];
		header[..4].copy_from_slice(&len.to_be_bytes());
		header[4..].copy_from_slice(&duration_ms.to_be_bytes());
		let data = std::slice::from_raw_parts(ptr, len as usize);
		let written = output.tcp.write_all(&header).and_then(|_| output.tcp.write_all(data));
		let _ = buffer.Unlock();
		written?;
	}
	Ok(())
}

/// Encodes `count` frames of one NV12 colour the way a call sends them, and
/// returns the access units, for the receive side's decoder test.
#[cfg(test)]
pub(crate) fn encode_solid_frames_for_test(colour: (u8, u8, u8), count: usize) -> Vec<Vec<u8>> {
	use std::{io::Read, net::TcpListener};
	let listener = TcpListener::bind("127.0.0.1:0").unwrap();
	let port = listener.local_addr().unwrap().port();
	let reader = std::thread::spawn(move || {
		let (mut conn, _) = listener.accept().unwrap();
		let mut units = Vec::new();
		let mut header = [0u8; 8];
		while conn.read_exact(&mut header).is_ok() {
			let mut unit = vec![0u8; u32::from_be_bytes(header[..4].try_into().unwrap()) as usize];
			conn.read_exact(&mut unit).unwrap();
			units.push(unit);
		}
		units
	});
	let shape = ShapePicker::new(video_shape::SCREEN_STEPS, TARGET_BITRATE, Instant::now());
	let mut output = open_output(port, shape, TARGET_BITRATE).unwrap();
	let (w, h) = (CAPTURE_WIDTH as usize, CAPTURE_HEIGHT as usize);
	let mut frame = vec![colour.0; w * h];
	frame.extend(std::iter::repeat_n([colour.1, colour.2], w * h / 4).flatten());
	let no_keyframe = Arc::new(AtomicBool::new(false));
	for i in 0..count {
		unsafe {
			let buffer = MFCreateMemoryBuffer(frame.len() as u32).unwrap();
			let mut ptr: *mut u8 = std::ptr::null_mut();
			buffer.Lock(&mut ptr, None, None).unwrap();
			std::ptr::copy_nonoverlapping(frame.as_ptr(), ptr, frame.len());
			buffer.Unlock().unwrap();
			buffer.SetCurrentLength(frame.len() as u32).unwrap();
			let sample = MFCreateSample().unwrap();
			sample.AddBuffer(&buffer).unwrap();
			sample.SetSampleTime(i as i64 * 333_333).unwrap();
			sample.SetSampleDuration(333_333).unwrap();
			encode(&mut output, &sample, &no_keyframe).unwrap();
		}
	}
	unsafe {
		let _ = output.encoder.ProcessMessage(MFT_MESSAGE_NOTIFY_END_OF_STREAM, 0);
		let _ = output.encoder.ProcessMessage(windows::Win32::Media::MediaFoundation::MFT_MESSAGE_COMMAND_DRAIN, 0);
	}
	let _ = drain_encoder_output(&mut output);
	drop(output);
	reader.join().unwrap()
}

#[cfg(test)]
mod tests {
	use std::{io::Read, net::TcpListener};

	use super::*;

	#[test]
	fn the_video_clock_follows_the_real_frame_rate() {
		let mut clock = FrameClock::default();
		// A camera on a 30 fps format delivering 10 frames a second.
		let durations: Vec<u32> = (0..5).map(|i| clock.duration_ms(Some(i * 1_000_000), 333_333)).collect();
		assert_eq!(durations, [33, 100, 100, 100, 100]);
		// Real 30 fps keeps its thirds of a millisecond instead of running 1% slow.
		let mut clock = FrameClock::default();
		let total: u32 = (0..31).map(|i| clock.duration_ms(Some(i * 333_333), 333_333)).sum();
		assert_eq!(total, 1033, "31 frames of 33.33 ms");
		// No capture time, or a jump back: the frame's own duration.
		let mut clock = FrameClock::default();
		assert_eq!(clock.duration_ms(None, 666_666), 66);
		let mut clock = FrameClock::default();
		clock.duration_ms(Some(5_000_000), 333_333);
		let carry = clock.carry;
		assert_eq!(clock.duration_ms(Some(0), 333_333), ((333_333 + carry) / 10_000) as u32);
	}

	#[test]
	fn video_bitrate_backs_off_on_loss_and_respects_the_relay_and_the_cap() {
		VIDEO_CAP_BPS.store(SCREEN_BITRATE, Ordering::Relaxed);
		VIDEO_TARGET_BPS.store(SCREEN_BITRATE, Ordering::Relaxed);
		set_video_network_feedback(25, 0, 0);
		assert_eq!(VIDEO_TARGET_BPS.load(Ordering::Relaxed), 700_000, "heavy loss cuts 30%");
		set_video_network_feedback(5, 0, 0);
		assert_eq!(VIDEO_TARGET_BPS.load(Ordering::Relaxed), 630_000, "some loss cuts 10%");
		for _ in 0..40 {
			set_video_network_feedback(0, 0, 0);
		}
		assert_eq!(VIDEO_TARGET_BPS.load(Ordering::Relaxed), SCREEN_BITRATE, "clean reports climb back to the cap");
		set_video_network_feedback(0, 400_000, 0);
		assert_eq!(VIDEO_TARGET_BPS.load(Ordering::Relaxed), 360_000, "never above the relay's estimate");
		set_video_network_feedback(0, 0, 80);
		assert_eq!(VIDEO_TARGET_BPS.load(Ordering::Relaxed), 432_000, "a short round trip raises it faster");
		set_video_network_feedback(0, 400_000, 80);
		for _ in 0..20 {
			set_video_network_feedback(50, 0, 80);
		}
		assert_eq!(VIDEO_TARGET_BPS.load(Ordering::Relaxed), MIN_BITRATE, "never below the floor");
		// The peer's downlink lowers the start but never raises it (same
		// statics, so in the same test).
		VIDEO_CAP_BPS.store(TARGET_BITRATE, Ordering::Relaxed);
		VIDEO_TARGET_BPS.store(TARGET_BITRATE, Ordering::Relaxed);
		set_peer_downlink(400_000);
		assert_eq!(VIDEO_TARGET_BPS.load(Ordering::Relaxed), 320_000);
		set_peer_downlink(5_000_000);
		assert_eq!(VIDEO_TARGET_BPS.load(Ordering::Relaxed), 320_000, "a fast downlink isn't a reason to jump up");
		// A camera turned on after the peer told its downlink starts there.
		set_peer_downlink(400_000);
		assert_eq!(start_bitrate(TARGET_BITRATE, false), 320_000);
		VIDEO_TARGET_BPS.store(200_000, Ordering::Relaxed);
		assert_eq!(start_bitrate(TARGET_BITRATE, true), 200_000, "a camera opened again keeps its bitrate");
		set_peer_downlink(20_000);
		assert_eq!(VIDEO_TARGET_BPS.load(Ordering::Relaxed), MIN_BITRATE, "never below the floor");
		reset_for_new_call();
		assert_eq!(start_bitrate(TARGET_BITRATE, false), TARGET_BITRATE, "the next call knows nothing of it");
	}

	#[test]
	#[ignore]
	fn screen_share_sends_h264_starting_with_a_keyframe() {
		let listener = TcpListener::bind("127.0.0.1:0").unwrap();
		let port = listener.local_addr().unwrap().port();
		let reader = std::thread::spawn(move || {
			let (mut conn, _) = listener.accept().unwrap();
			let mut frames = Vec::new();
			let mut header = [0u8; 8];
			while frames.len() < 5 && conn.read_exact(&mut header).is_ok() {
				let len = u32::from_be_bytes(header[..4].try_into().unwrap()) as usize;
				let duration_ms = u32::from_be_bytes(header[4..].try_into().unwrap());
				let mut payload = vec![0u8; len];
				conn.read_exact(&mut payload).unwrap();
				frames.push((duration_ms, payload));
			}
			frames
		});

		unsafe {
			let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
		}
		foundation::ensure_started();
		let primary = ShareTarget::Monitor { left: 0, top: 0, width: 1920, height: 1080 };
		let mut session = open_session(port, VideoSource::Screen(primary), None, false).unwrap();
		let stop = Arc::new(AtomicBool::new(false));
		let stopper = Arc::clone(&stop);
		std::thread::spawn(move || {
			std::thread::sleep(Duration::from_secs(3));
			stopper.store(true, Ordering::Relaxed);
		});
		encode_loop(
			&mut session,
			&stop,
			&Arc::new(Mutex::new(None)),
			&Arc::new(AtomicBool::new(false)),
			&Arc::new(AtomicBool::new(false)),
			&mut |_| {},
		);
		shutdown_session(&session);
		drop(session);

		let frames = reader.join().unwrap();
		assert_eq!(frames.len(), 5, "the encoder produced too few frames in three seconds");
		let nal_types =
			|unit: &[u8]| -> Vec<u8> { unit.windows(4).filter(|w| w[..3] == [0, 0, 1]).map(|w| w[3] & 0x1f).collect() };
		let first = nal_types(&frames[0].1);
		assert!(first.contains(&7) && first.contains(&8) && first.contains(&5), "first unit NAL types: {first:?}");
		for (duration_ms, _) in &frames[1..] {
			assert!((40..200).contains(duration_ms), "frame duration {duration_ms}");
		}
	}
}
