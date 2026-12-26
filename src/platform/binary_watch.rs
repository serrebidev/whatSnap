//! Linux: notices that a package upgrade replaced the program while it runs.

use std::os::unix::fs::MetadataExt;

use crate::{UiCommand, platform::paths::current_exe, ui::wake::UiCommandSender};

/// `(device, inode)` of a path, following symlinks. `/proc/self/exe` keeps
/// answering for a deleted file, so after an upgrade replaces the executable the
/// running copy and the file on disk stop naming the same inode.
fn identity(path: &std::path::Path) -> Option<(u64, u64)> {
	std::fs::metadata(path).ok().map(|m| (m.dev(), m.ino()))
}

fn replaced(running: Option<(u64, u64)>, on_disk: Option<(u64, u64)>) -> bool {
	matches!((running, on_disk), (Some(a), Some(b)) if a != b)
}

fn binary_replaced() -> bool {
	let Ok(exe) = current_exe() else { return false };
	replaced(identity(std::path::Path::new("/proc/self/exe")), identity(&exe))
}

/// Asks the UI to restart onto the new binary every so often until it does.
/// The UI side defers while a call, a recording, an open dialog, or unsent
/// text is in flight, so an upgrade never cuts those off.
pub fn start(tx: UiCommandSender) {
	crate::util::spawn_named("replaced binary watch", move || {
		loop {
			std::thread::sleep(std::time::Duration::from_secs(20));
			if binary_replaced() {
				let _ = tx.send(UiCommand::BinaryReplaced);
			}
		}
	});
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn replaced_only_when_both_inodes_known_and_different() {
		assert!(replaced(Some((1, 10)), Some((1, 11))));
		assert!(!replaced(Some((1, 10)), Some((1, 10))));
		assert!(replaced(Some((1, 10)), Some((2, 10))));
		assert!(!replaced(None, Some((1, 10))));
		assert!(!replaced(Some((1, 10)), None));
		assert!(!replaced(None, None));
	}
}
