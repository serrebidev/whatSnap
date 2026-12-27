use std::{
	io::{Read, Write},
	sync::Mutex,
};

#[cfg(target_os = "windows")]
use windows::{
	Win32::{
		Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE},
		System::Threading::{CreateMutexW, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
		UI::WindowsAndMessaging::{AllowSetForegroundWindow, MB_ICONWARNING, MB_OK, MessageBoxW},
	},
	core::w,
};

use crate::backend::pipe::{PipeListener, PipeStream};

#[cfg(target_os = "windows")]
const MUTEX_NAME: windows::core::PCWSTR = w!("whaNTV-SingleInstance-9f3b2e7a-4c1d-4e2a-b6a0-mutex");
const ACTIVATE_PIPE_NAME: &str = "whantv-activate-9f3b2e7a";

pub struct InstanceLock {
	#[cfg(target_os = "windows")]
	handle: HANDLE,
	/// Locked for as long as it's open.
	#[cfg(not(target_os = "windows"))]
	_file: Option<std::fs::File>,
}

#[cfg(target_os = "windows")]
impl Drop for InstanceLock {
	fn drop(&mut self) {
		unsafe {
			let _ = CloseHandle(self.handle);
		}
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchRequest {
	Link(String),
	Files(Vec<String>),
	/// Text typed into a notification's reply box. Only the toast activator
	/// makes one; a hand-off from another launch never decodes to it.
	Reply {
		jid: String,
		account: Option<String>,
		text: String,
	},
}

const FILES_HEADER: &str = "files\n";
const RESTART_FLAG_PREFIX: &str = "--restart-after-pid=";

pub fn is_restart_flag(arg: &str) -> bool {
	arg.starts_with(RESTART_FLAG_PREFIX)
}

/// Waits for a restarting copy to exit and release its single-instance lock.
pub fn wait_for_previous_instance(mut args: impl Iterator<Item = String>) {
	let Some(pid) = args.find_map(|arg| arg.strip_prefix(RESTART_FLAG_PREFIX).and_then(|s| s.parse::<u32>().ok()))
	else {
		return;
	};
	if pid == 0 || pid == std::process::id() {
		return;
	}
	#[cfg(not(target_os = "windows"))]
	for _ in 0..200 {
		if !std::path::Path::new(&format!("/proc/{pid}")).exists() {
			return;
		}
		std::thread::sleep(std::time::Duration::from_millis(100));
	}
	#[cfg(target_os = "windows")]
	unsafe {
		if let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
			let _ = WaitForSingleObject(handle, 20_000);
			let _ = CloseHandle(handle);
		}
	}
}

/// `hidden` starts the new copy in the tray, without showing its window.
pub fn spawn_restarted_copy(hidden: bool) -> std::io::Result<()> {
	#[cfg(target_os = "windows")]
	let program = crate::platform::paths::current_exe()?;
	#[cfg(not(target_os = "windows"))]
	let program = crate::platform::paths::launch_path()?;
	let mut command = std::process::Command::new(program);
	command.arg(format!("{RESTART_FLAG_PREFIX}{}", std::process::id()));
	if hidden {
		command.arg(crate::platform::autostart::BACKGROUND_FLAG);
	}
	command.spawn()?;
	Ok(())
}

impl LaunchRequest {
	fn encode(&self) -> String {
		match self {
			LaunchRequest::Link(link) => link.clone(),
			LaunchRequest::Files(paths) => format!("{FILES_HEADER}{}", paths.join("\n")),
			LaunchRequest::Reply { jid, account, .. } => crate::platform::app_link::open_link(jid, account.as_deref()),
		}
	}

	fn decode(text: &str) -> Option<LaunchRequest> {
		if let Some(paths) = text.strip_prefix(FILES_HEADER) {
			let paths: Vec<String> = paths.lines().filter(|p| !p.is_empty()).map(str::to_string).collect();
			return (!paths.is_empty()).then_some(LaunchRequest::Files(paths));
		}
		(!text.is_empty()).then(|| LaunchRequest::Link(text.to_string()))
	}
}

/// Takes the single-instance lock, or returns None when another copy has it.
#[cfg(target_os = "windows")]
fn try_lock() -> Option<InstanceLock> {
	let Ok(handle) = (unsafe { CreateMutexW(None, true, MUTEX_NAME) }) else {
		return Some(InstanceLock { handle: HANDLE::default() });
	};
	if unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
		return Some(InstanceLock { handle });
	}
	unsafe {
		let _ = CloseHandle(handle);
	}
	None
}

#[cfg(not(target_os = "windows"))]
fn try_lock() -> Option<InstanceLock> {
	let Ok(file) = std::fs::File::create(crate::backend::pipe::server_address("whatsnap.lock")) else {
		return Some(InstanceLock { _file: None });
	};
	match file.try_lock() {
		Err(std::fs::TryLockError::WouldBlock) => None,
		_ => Some(InstanceLock { _file: Some(file) }),
	}
}

/// Whether another copy already holds the single-instance lock.
pub fn is_running() -> bool {
	try_lock().is_none()
}

pub fn acquire_or_activate_existing(request: Option<&LaunchRequest>) -> Option<InstanceLock> {
	let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
	loop {
		if let Some(lock) = try_lock() {
			return Some(lock);
		}
		match request_activate(request) {
			Activation::Done => return None,
			// A copy started as administrator never lets this one in, so
			// waiting won't help.
			Activation::Denied => break,
			Activation::NotListening if std::time::Instant::now() >= deadline => break,
			Activation::NotListening => std::thread::sleep(std::time::Duration::from_millis(200)),
		}
	}
	show_unreachable_message();
	None
}

fn show_unreachable_message() {
	crate::i18n::set_language(crate::settings::Settings::load().language);
	let text = crate::i18n::tr(
		"whatSnap is already running, but this copy can't reach it. It may have been started as administrator. Close whatSnap in Task Manager, then start it again.",
	);
	#[cfg(not(target_os = "windows"))]
	eprintln!("{text}");
	#[cfg(target_os = "windows")]
	unsafe {
		let text: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
		MessageBoxW(None, windows::core::PCWSTR(text.as_ptr()), w!("whatSnap"), MB_OK | MB_ICONWARNING);
	}
}

enum Activation {
	Done,
	Denied,
	NotListening,
}

fn request_activate(request: Option<&LaunchRequest>) -> Activation {
	let message = match request {
		Some(request) => format!("activate\n{}", request.encode()),
		None => "activate".to_string(),
	};
	match PipeStream::connect(ACTIVATE_PIPE_NAME) {
		Ok(mut stream) => {
			// Only the foreground process (this one, just launched) may hand
			// the foreground on. The pipe names the copy that answers, which a
			// window title can't do reliably: the main window may not exist
			// yet, and other windows share the title.
			#[cfg(target_os = "windows")]
			if let Some(pid) = stream.server_pid() {
				unsafe {
					let _ = AllowSetForegroundWindow(pid);
				}
			}
			let _ = stream.write_all(message.as_bytes());
			Activation::Done
		}
		Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => Activation::Denied,
		Err(_) => Activation::NotListening,
	}
}

type ActivationHandler = Box<dyn Fn(Option<LaunchRequest>) + Send>;

/// Who handles a hand-off, and the hand-offs that came before there was
/// anyone to.
struct Activations {
	handler: Option<ActivationHandler>,
	waiting: Vec<Option<LaunchRequest>>,
}

static ACTIVATIONS: Mutex<Activations> = Mutex::new(Activations { handler: None, waiting: Vec::new() });

/// Whether a request is a notification button that works without the window
/// (Mark as read, a reply), so it must not bring whatSnap to the front.
pub fn works_in_background(request: &Option<LaunchRequest>) -> bool {
	match request {
		Some(LaunchRequest::Reply { .. }) => true,
		Some(LaunchRequest::Link(link)) => {
			matches!(crate::platform::app_link::parse(link), Some(crate::platform::app_link::AppLink::MarkRead { .. }))
		}
		_ => false,
	}
}

/// Hands a request to the running window, or keeps it until there is one.
pub(crate) fn deliver(request: Option<LaunchRequest>) {
	let mut activations = ACTIVATIONS.lock().unwrap_or_else(|e| e.into_inner());
	match &activations.handler {
		Some(handler) => handler(request),
		None => activations.waiting.push(request),
	}
}

/// Says what to do with a hand-off from a later launch, including any that
/// arrived while the window was still being built.
pub fn on_activation(handler: impl Fn(Option<LaunchRequest>) + Send + 'static) {
	let mut activations = ACTIVATIONS.lock().unwrap_or_else(|e| e.into_inner());
	for request in std::mem::take(&mut activations.waiting) {
		handler(request);
	}
	activations.handler = Some(Box::new(handler));
}

/// Opens the pipe later launches hand off to. Called as soon as this copy
/// holds the mutex, so a launch never finds the mutex taken and nobody
/// answering while this copy is still starting up; what arrives early waits
/// for [`on_activation`].
pub fn listen_for_activation() {
	crate::util::spawn_named("single instance", move || {
		let mut listener = loop {
			match PipeListener::bind(ACTIVATE_PIPE_NAME) {
				Ok(listener) => break listener,
				Err(_) => std::thread::sleep(std::time::Duration::from_millis(500)),
			}
		};
		loop {
			let Ok(mut conn) = listener.accept() else {
				// Couldn't make the next instance; don't spin on it.
				std::thread::sleep(std::time::Duration::from_secs(1));
				continue;
			};
			// Read each hand-off on its own thread: one that connects and
			// never finishes must not keep every later launch waiting.
			crate::util::spawn_named("single instance client", move || {
				let mut message = String::new();
				let _ = (&mut conn).take(1024 * 1024).read_to_string(&mut message);
				if !message.starts_with("activate") {
					return;
				}
				deliver(message.split_once('\n').and_then(|(_, rest)| LaunchRequest::decode(rest)));
			});
		}
	});
}

#[cfg(test)]
mod tests {
	use super::LaunchRequest;

	#[test]
	fn hand_off_round_trips() {
		for request in [
			LaunchRequest::Link("whatsapp://send?text=hi".to_string()),
			LaunchRequest::Files(vec![r"C:\Users\a\photo.jpg".to_string(), r"D:\notes final.pdf".to_string()]),
		] {
			assert_eq!(LaunchRequest::decode(&request.encode()), Some(request));
		}
		assert_eq!(LaunchRequest::decode(""), None);
		assert_eq!(LaunchRequest::decode("files\n"), None);
	}
}
