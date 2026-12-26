//! Updates a copy installed from whatSnap.rpm: downloads the Development Build's RPM, checks its
//! signature and has DNF install it. ship-shape finds the update but only installs archives over
//! the program's own folder, which belongs to root here.
use std::{
	fs,
	io::Read,
	path::{Path, PathBuf},
	process::Command,
	sync::atomic::{AtomicBool, Ordering},
	time::Duration,
};

use minisign_verify::{PublicKey, Signature};
use ship_shape::{UpdateAvailableResult, UpdateChannel, UpdateCheckOutcome};
use wx_utils::progress::{Ended, Progress, run_without_estimate};
use wxdragon::{ffi, prelude::*, window::WxWidget};

use super::update_check::{MINISIGN_PUBLIC_KEY, updater_config};
use crate::i18n;

const INSTALL_DIR: &str = "/opt/whatsnap";
/// whatSnap's own package, and the one from serrebidev's repository that it replaces.
const PACKAGES: [&str; 2] = ["whatsnap", "serrebi-whatsnap"];
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);

static BUSY: AtomicBool = AtomicBool::new(false);

/// Held while a check or an update runs, so that a second one can't start beside it.
struct Busy;

impl Busy {
	fn acquire() -> Option<Self> {
		(!BUSY.swap(true, Ordering::SeqCst)).then_some(Self)
	}
}

impl Drop for Busy {
	fn drop(&mut self) {
		BUSY.store(false, Ordering::SeqCst);
	}
}

/// The main window's handle, which can cross threads. Only used on the UI thread.
#[derive(Clone, Copy)]
struct Parent(usize);

impl WxWidget for Parent {
	fn handle_ptr(&self) -> *mut ffi::wxd_Window_t {
		self.0 as *mut ffi::wxd_Window_t
	}
}

pub fn is_rpm_copy() -> bool {
	let Ok(exe) = super::paths::current_exe() else { return false };
	if !exe.starts_with(INSTALL_DIR) {
		return false;
	}
	let owner = Command::new("/usr/bin/rpm").args(["-qf", "--qf", "%{NAME}"]).arg(exe).output();
	owner.is_ok_and(|o| o.status.success() && PACKAGES.iter().any(|name| o.stdout == name.as_bytes()))
}

pub fn run(frame: &Frame, automatic: bool) {
	let Some(busy) = Busy::acquire() else { return };
	let parent = Parent(frame.handle_ptr() as usize);
	crate::util::spawn_named("RPM update check", move || {
		let outcome = ship_shape::check_for_updates(&updater_config(), UpdateChannel::Dev);
		wx_utils::post_to_ui(move || match outcome {
			Ok(UpdateCheckOutcome::UpdateAvailable(update)) => offer(parent, busy, update),
			Ok(UpdateCheckOutcome::UpToDate(_)) if !automatic => {
				show(parent, i18n::tr("No whatSnap update is available."), MessageDialogStyle::IconInformation);
			}
			Err(_) if !automatic => show(
				parent,
				i18n::tr("Could not check for updates. Check your internet connection and try again."),
				MessageDialogStyle::IconError,
			),
			_ => {}
		});
	});
}

fn offer(parent: Parent, busy: Busy, update: UpdateAvailableResult) {
	let notes = ship_shape::ui::markdown_to_text(&update.release_notes);
	if !ship_shape::ui::show_update_dialog(&parent, &update.latest_version, &notes, "whatSnap") {
		return;
	}
	let work = move |progress: &Progress| download(&update, progress);
	run_without_estimate(
		&parent,
		i18n::tr("whatSnap updates"),
		i18n::tr("Downloading update..."),
		work,
		move |rpm, ended| {
			if ended == Ended::Cancelled {
				return;
			}
			match rpm {
				Ok(rpm) => install(parent, busy, rpm),
				Err(e) => {
					let message =
						i18n::tr_fmt("The update could not be downloaded, so nothing was installed: {}", &[&e]);
					show(parent, &message, MessageDialogStyle::IconError);
				}
			}
		},
	);
}

/// The release has whatSnap.rpm beside the archive that ship-shape looks for.
fn rpm_url(archive_url: &str) -> Option<String> {
	Some(format!("{}.rpm", archive_url.strip_suffix(".tar.gz")?))
}

/// Downloads the RPM into this user's own cache, and leaves it there only if its signature is right.
fn download(update: &UpdateAvailableResult, progress: &Progress) -> Result<PathBuf, String> {
	let url = rpm_url(&update.download_url).ok_or("the release has no RPM")?;
	let config = ureq::Agent::config_builder()
		.timeout_connect(Some(Duration::from_secs(30)))
		.timeout_global(Some(DOWNLOAD_TIMEOUT))
		.build();
	let http = ureq::Agent::new_with_config(config);
	let get = |url: &str| http.get(url).header("User-Agent", "whatSnap").call().map_err(|e| e.to_string());
	let signature = get(&format!("{url}.minisig"))?.body_mut().read_to_string().map_err(|e| e.to_string())?;
	let response = get(&url)?;
	let total = response.headers().get("Content-Length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok());
	let mut body = response.into_body();
	let mut reader = body.as_reader();
	let mut data = Vec::new();
	let mut chunk = [0u8; 64 * 1024];
	loop {
		if progress.is_cancelled() {
			return Err("cancelled".into());
		}
		let read = reader.read(&mut chunk).map_err(|e| e.to_string())?;
		if read == 0 {
			break;
		}
		data.extend_from_slice(&chunk[..read]);
		progress.set(data.len() as u64, total);
	}
	verify(&data, &signature, MINISIGN_PUBLIC_KEY)?;
	let path = super::paths::app_data_dir().join("update.rpm");
	fs::write(&path, &data).map_err(|e| e.to_string())?;
	Ok(path)
}

fn verify(data: &[u8], signature: &str, key: &str) -> Result<(), String> {
	let key = PublicKey::from_base64(key).map_err(|e| e.to_string())?;
	let signature = Signature::decode(signature).map_err(|e| e.to_string())?;
	key.verify(data, &signature, false).map_err(|e| e.to_string())
}

/// `pkexec` has the system ask for the password. DNF, rather than rpm itself, so that a
/// library the new version needs is installed with it.
fn install(parent: Parent, busy: Busy, rpm: PathBuf) {
	crate::util::spawn_named("RPM update", move || {
		let installed = dnf_install(&rpm);
		let _ = fs::remove_file(&rpm);
		wx_utils::post_to_ui(move || {
			let _busy = busy;
			if installed {
				// binary_watch restarts whatSnap once this is closed.
				show(
					parent,
					i18n::tr("The update is installed. whatSnap will restart by itself to use it."),
					MessageDialogStyle::IconInformation,
				);
			} else {
				show(parent, i18n::tr("The update was canceled or failed."), MessageDialogStyle::IconError);
			}
		});
	});
}

fn dnf_install(rpm: &Path) -> bool {
	let status = Command::new("/usr/bin/pkexec").args(["/usr/bin/dnf", "-y", "install"]).arg(rpm).status();
	status.is_ok_and(|s| s.success())
}

fn show(parent: Parent, message: &str, icon: MessageDialogStyle) {
	MessageDialog::builder(&parent, message, i18n::tr("whatSnap updates"))
		.with_style(MessageDialogStyle::OK | icon)
		.build()
		.show_modal();
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_rpm_is_beside_the_archive() {
		assert_eq!(rpm_url("https://e/latest/whatSnap.tar.gz").as_deref(), Some("https://e/latest/whatSnap.rpm"));
		assert_eq!(rpm_url("https://e/latest/whatSnap.zip"), None);
	}

	// The key and signature are the example in minisign-verify's documentation.
	#[test]
	fn only_the_signed_bytes_are_accepted() {
		let key = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
		let signature = "untrusted comment: signature from minisign secret key
RUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=
trusted comment: timestamp:1633700835\tfile:test\tprehashed
wLMDjy9FLAuxZ3q4NlEvkgtyhrr0gtTu6KC4KBJdITbbOeAi1zBIYo0v4iTgt8jJpIidRJnp94ABQkJAgAooBQ==";
		assert!(verify(b"test", signature, key).is_ok());
		assert!(verify(b"tesT", signature, key).is_err());
		assert!(verify(b"test", signature, MINISIGN_PUBLIC_KEY).is_err());
	}
}
