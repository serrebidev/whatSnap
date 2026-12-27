#[cfg(target_os = "windows")]
use windows::{
	Win32::System::Registry::{
		HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
		RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
	},
	core::PCWSTR,
};

#[cfg(target_os = "windows")]
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
#[cfg(target_os = "windows")]
const VALUE_NAME: &str = "whaNTV";
/// Carried by the Run entry so a start with Windows stays in the tray.
pub(crate) const BACKGROUND_FLAG: &str = "--background";

static BACKGROUND_START: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Reads the command line once at startup. Returns whether Windows started us.
pub fn note_launch_args(mut args: impl Iterator<Item = String>) -> bool {
	let background = args.any(|arg| arg == BACKGROUND_FLAG);
	BACKGROUND_START.store(background, std::sync::atomic::Ordering::SeqCst);
	background
}

/// Starts this run in the tray, as if Windows had started it: for a copy
/// started by a notification's button, which shouldn't open the window.
pub fn start_hidden() {
	BACKGROUND_START.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// The user asked for the window (clicked a notification) before it first
/// showed: it shows after all.
pub fn show_on_start() {
	BACKGROUND_START.store(false, std::sync::atomic::Ordering::SeqCst);
}

/// Whether this run was started by Windows at sign-in, not by the user.
pub fn started_in_background() -> bool {
	BACKGROUND_START.load(std::sync::atomic::Ordering::SeqCst)
}

/// Rewrites an existing Run entry, so one written by an older version (or by
/// the installer) gains the background flag and the current path.
pub fn refresh() {
	if is_enabled() {
		set_enabled(true);
	}
}

#[cfg(target_os = "windows")]
fn wide(s: &str) -> Vec<u16> {
	s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(target_os = "windows")]
pub fn is_enabled() -> bool {
	let key_name = wide(RUN_KEY);
	let value_name = wide(VALUE_NAME);
	unsafe {
		let mut hkey = Default::default();
		if RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(key_name.as_ptr()), Some(0), KEY_QUERY_VALUE, &mut hkey).is_err() {
			return false;
		}
		let found = RegQueryValueExW(hkey, PCWSTR(value_name.as_ptr()), None, None, None, None).is_ok();
		let _ = RegCloseKey(hkey);
		found
	}
}

#[cfg(target_os = "windows")]
pub fn set_enabled(enabled: bool) -> bool {
	let key_name = wide(RUN_KEY);
	let value_name = wide(VALUE_NAME);
	unsafe {
		let mut hkey = Default::default();
		let opened = RegCreateKeyExW(
			HKEY_CURRENT_USER,
			PCWSTR(key_name.as_ptr()),
			None,
			PCWSTR::null(),
			REG_OPTION_NON_VOLATILE,
			KEY_SET_VALUE,
			None,
			&mut hkey,
			None,
		);
		if opened.is_err() {
			return false;
		}

		let ok = if enabled {
			let Ok(exe) = std::env::current_exe() else {
				let _ = RegCloseKey(hkey);
				return false;
			};
			let quoted = format!("\"{}\" {BACKGROUND_FLAG}", exe.display());
			let data = wide(&quoted);
			let bytes = std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), data.len() * 2);
			RegSetValueExW(hkey, PCWSTR(value_name.as_ptr()), None, REG_SZ, Some(bytes)).is_ok()
		} else {
			let result = RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr()));
			result.is_ok() || result == windows::Win32::Foundation::ERROR_FILE_NOT_FOUND
		};

		let _ = RegCloseKey(hkey);
		ok
	}
}

/// The desktop's own list of programs to start at sign-in.
#[cfg(not(target_os = "windows"))]
fn desktop_entry() -> Option<std::path::PathBuf> {
	std::env::var_os("XDG_CONFIG_HOME")
		.map(std::path::PathBuf::from)
		.filter(|dir| dir.is_absolute())
		.or_else(|| std::env::home_dir().map(|home| home.join(".config")))
		.map(|dir| dir.join("autostart").join("whatsnap.desktop"))
}

#[cfg(not(target_os = "windows"))]
pub fn is_enabled() -> bool {
	desktop_entry().is_some_and(|path| path.is_file())
}

#[cfg(not(target_os = "windows"))]
pub fn set_enabled(enabled: bool) -> bool {
	let Some(path) = desktop_entry() else { return false };
	if !enabled {
		return std::fs::remove_file(&path).is_ok() || !path.exists();
	}
	let Ok(exe) = crate::platform::paths::launch_path() else { return false };
	let entry = format!(
		"[Desktop Entry]\nType=Application\nName=whatSnap\nIcon=whatsnap\nExec={} {BACKGROUND_FLAG}\n",
		exec_quoted(&exe.to_string_lossy())
	);
	path.parent().is_some_and(|dir| std::fs::create_dir_all(dir).is_ok()) && std::fs::write(&path, entry).is_ok()
}

/// `path` as one argument of an Exec line: quoted, with the quoted characters
/// escaped for the Exec line and once more for the desktop file, and `%`
/// doubled so it isn't read as a field code.
#[cfg(not(target_os = "windows"))]
fn exec_quoted(path: &str) -> String {
	let mut out = String::from("\"");
	for c in path.chars() {
		match c {
			'\\' => out.push_str("\\\\\\\\"),
			'"' | '`' | '$' => out.extend(["\\\\", c.encode_utf8(&mut [0; 4])]),
			'%' => out.push_str("%%"),
			_ => out.push(c),
		}
	}
	out.push('"');
	out
}

#[cfg(all(test, not(target_os = "windows")))]
mod tests {
	#[test]
	fn exec_lines_keep_odd_paths_whole() {
		assert_eq!(super::exec_quoted("/opt/what snap/100%"), r#""/opt/what snap/100%%""#);
		assert_eq!(super::exec_quoted(r"/a$b\c"), r#""/a\\$b\\\\c""#);
	}
}
