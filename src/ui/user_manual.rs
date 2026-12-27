//! The user manual is built into the app, so it is always there and always
//! matches the version running. F1 writes it out next to whatSnap's data
//! and opens it in whatever app Windows uses for Markdown files.

const MANUAL: &str = include_str!("../../doc/readme.md");
const FILE_NAME: &str = "whatSnap User Manual.md";
const MANUAL_FR: &str = include_str!("../../doc/readme.fr.md");
const FILE_NAME_FR: &str = "Manuel d'utilisation de whatSnap.md";
const MANUAL_ID: &str = include_str!("../../doc/readme.id.md");
const FILE_NAME_ID: &str = "Panduan Pengguna whatSnap.md";
const MANUAL_IT: &str = include_str!("../../doc/readme.it.md");
const FILE_NAME_IT: &str = "Manuale utente di whatSnap.md";
const MANUAL_NL: &str = include_str!("../../doc/readme.nl.md");
const FILE_NAME_NL: &str = "Gebruikershandleiding van whatSnap.md";

/// The manual in the interface language, when there is one, and its file name.
fn manual_for(language: &str) -> (&'static str, &'static str) {
	match language {
		"fr" => (MANUAL_FR, FILE_NAME_FR),
		"id" => (MANUAL_ID, FILE_NAME_ID),
		"it" => (MANUAL_IT, FILE_NAME_IT),
		"nl" => (MANUAL_NL, FILE_NAME_NL),
		_ => (MANUAL, FILE_NAME),
	}
}

/// Writes the built-in manual for `language` to `dir` (replacing an older
/// copy) and returns where it went.
fn write_manual(dir: &std::path::Path, language: &str) -> std::io::Result<std::path::PathBuf> {
	let (manual, file_name) = manual_for(language);
	std::fs::create_dir_all(dir)?;
	let path = dir.join(file_name);
	std::fs::write(&path, manual)?;
	Ok(path)
}

/// Opens the user manual in the default app for `.md` files.
pub(crate) fn show(announcer: wxdragon::prelude::StaticText) {
	match write_manual(&crate::platform::paths::app_data_dir(), crate::i18n::current_language().as_str()) {
		Ok(path) => crate::platform::shell_open::open_file(&path),
		Err(e) => {
			eprintln!("[MANUAL] writing the user manual failed: {e}");
			crate::platform::announce::announce(announcer, crate::i18n::tr("Could not open the user manual."));
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_manual_is_written_out_whole() {
		let dir = std::env::temp_dir().join(format!("whatsnap-manual-test-{}", std::process::id()));
		let path = write_manual(&dir, "en").unwrap();
		assert_eq!(path.file_name().unwrap(), FILE_NAME);
		assert_eq!(std::fs::read_to_string(&path).unwrap(), MANUAL);
		assert!(MANUAL.starts_with("# whatSnap User Manual"));
		let _ = std::fs::remove_dir_all(dir);
	}

	#[test]
	fn french_gets_the_french_manual() {
		let dir = std::env::temp_dir().join(format!("whatsnap-manual-fr-test-{}", std::process::id()));
		let path = write_manual(&dir, "fr").unwrap();
		assert_eq!(path.file_name().unwrap(), FILE_NAME_FR);
		assert_eq!(std::fs::read_to_string(&path).unwrap(), MANUAL_FR);
		assert!(MANUAL_FR.starts_with("# Manuel d'utilisation de whatSnap"));
		let _ = std::fs::remove_dir_all(dir);
	}

	#[test]
	fn indonesian_gets_the_indonesian_manual() {
		let dir = std::env::temp_dir().join(format!("whatsnap-manual-id-test-{}", std::process::id()));
		let path = write_manual(&dir, "id").unwrap();
		assert_eq!(path.file_name().unwrap(), FILE_NAME_ID);
		assert_eq!(std::fs::read_to_string(&path).unwrap(), MANUAL_ID);
		assert!(MANUAL_ID.starts_with("# Panduan Pengguna whatSnap"));
		let _ = std::fs::remove_dir_all(dir);
	}

	#[test]
	fn italian_gets_the_italian_manual() {
		let dir = std::env::temp_dir().join(format!("whatsnap-manual-it-test-{}", std::process::id()));
		let path = write_manual(&dir, "it").unwrap();
		assert_eq!(path.file_name().unwrap(), FILE_NAME_IT);
		assert_eq!(std::fs::read_to_string(&path).unwrap(), MANUAL_IT);
		assert!(MANUAL_IT.starts_with("# Manuale utente di whatSnap"));
		let _ = std::fs::remove_dir_all(dir);
	}

	#[test]
	fn dutch_gets_the_dutch_manual() {
		let dir = std::env::temp_dir().join(format!("whatsnap-manual-nl-test-{}", std::process::id()));
		let path = write_manual(&dir, "nl").unwrap();
		assert_eq!(path.file_name().unwrap(), FILE_NAME_NL);
		assert_eq!(std::fs::read_to_string(&path).unwrap(), MANUAL_NL);
		assert!(MANUAL_NL.starts_with("# Gebruikershandleiding van whatSnap"));
		let _ = std::fs::remove_dir_all(dir);
	}
}
