use std::sync::Arc;

use ship_shape::{InstallKind, UpdateChannel, UpdaterConfig, ui::CheckTrigger};
use wxdragon::prelude::*;

use crate::{UiCommand, ui::wake::UiCommandSender};

const GITHUB_REPO: &str = "aryanchoudharypro/whatSnap";
const MINISIGN_PUBLIC_KEY: &str = "RWRUQ+Jzp5ml2vlGDcLi1g+HxqNGOYXekOc/l1DQ264MgZP8C9EZZSKM";

#[cfg(target_os = "linux")]
fn install_kind() -> InstallKind {
	if crate::platform::paths::appimage().is_some() { InstallKind::Installer } else { InstallKind::Portable }
}

#[cfg(not(target_os = "linux"))]
fn install_kind() -> InstallKind {
	let installed = std::env::current_exe()
		.ok()
		.and_then(|exe| exe.parent().map(|dir| dir.join("unins000.exe")))
		.is_some_and(|uninstaller| uninstaller.exists());
	if installed { InstallKind::Installer } else { InstallKind::Portable }
}

/// A Linux copy replaces its AppImage, or the files in its own folder. In a folder this
/// user can't write to, whatever put it there updates it instead.
#[cfg(target_os = "linux")]
fn can_update_itself() -> bool {
	use std::os::unix::ffi::OsStrExt;
	crate::platform::paths::launch_path()
		.ok()
		.and_then(|exe| std::ffi::CString::new(exe.parent()?.as_os_str().as_bytes()).ok())
		.is_some_and(|dir| unsafe { libc::access(dir.as_ptr(), libc::W_OK) } == 0)
}

/// Since 0.2.0 there is only the development channel: builds come out too often
/// for a separate stable channel to be worth following, so it can't be chosen.
pub fn run(frame: &Frame, ui_tx: &UiCommandSender, automatic: bool) {
	#[cfg(target_os = "linux")]
	if !can_update_itself() {
		if !automatic {
			let message = crate::i18n::tr("Update this build from the source you installed it from.");
			MessageDialog::builder(frame, message, crate::i18n::tr("whatSnap updates"))
				.with_style(MessageDialogStyle::OK | MessageDialogStyle::IconInformation)
				.build()
				.show_modal();
		}
		return;
	}
	let config = Arc::new(updater_config());
	let trigger = if automatic { CheckTrigger::Automatic } else { CheckTrigger::Manual };
	let tx = ui_tx.clone();
	ship_shape::ui::run_update_check_with_exit_handler(config, frame, UpdateChannel::Dev, trigger, move || {
		let _ = tx.send(UiCommand::ExitApp);
	});
}

/// Started in the tray: checks now and, if there is an update, says so in a
/// notification. The update dialog itself waits until the window is opened.
pub fn notify_if_available(ui_tx: &UiCommandSender) {
	#[cfg(target_os = "linux")]
	if !can_update_itself() {
		return;
	}
	let tx = ui_tx.clone();
	crate::util::spawn_named("update check", move || {
		if let Ok(ship_shape::UpdateCheckOutcome::UpdateAvailable(result)) =
			ship_shape::check_for_updates(&updater_config(), UpdateChannel::Dev)
		{
			let _ = tx.send(UiCommand::UpdateAvailableInTray(result.latest_version));
		}
	});
}

fn updater_config() -> UpdaterConfig {
	let config =
		UpdaterConfig::new(GITHUB_REPO, "whatSnap", "whatSnap", MINISIGN_PUBLIC_KEY, env!("CARGO_PKG_VERSION"))
			.with_commit(env!("WHATSNAP_COMMIT_HASH"))
			.with_install_kind(install_kind());
	// On Linux the packages are whatSnap.AppImage and whatSnap.tar.gz, built for x64 only.
	// The arm64 packages are whatSnap-arm64.zip and whatSnap_setup-arm64.exe; x64 stays unsuffixed.
	#[cfg(target_arch = "aarch64")]
	let config = config.with_asset_suffix("-arm64");
	config
}
