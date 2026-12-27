use std::{
	env,
	path::{Path, PathBuf},
	process::Command,
};

use shipfitter::{
	build::{configure_file, embed_commit_info, target_profile_dir},
	docs::{Page, convert},
	windows::{VersionInfo, embed_manifest},
};

/// libopus 1.6.1 from third_party/opus, with its neural decoder features that
/// calls use (src/audio/libopus.rs): Deep PLC (packet-loss concealment), and
/// OSCE - LACE/NoLACE speech enhancement and the blind bandwidth extension that
/// turns a 16 kHz call into 48 kHz sound. DRED stays off (its data isn't kept).
fn build_libopus() {
	println!("cargo:rerun-if-changed=third_party/opus");
	let out = cmake::Config::new("third_party/opus")
		.define("OPUS_DEEP_PLC", "ON")
		.define("OPUS_DRED", "OFF")
		.define("OPUS_OSCE", "ON")
		// The bandwidth extension: only libopus's autotools build defines it.
		.cflag("-DENABLE_OSCE_BWE")
		.define("OPUS_BUILD_TESTING", "OFF")
		.define("OPUS_BUILD_PROGRAMS", "OFF")
		.define("OPUS_BUILD_SHARED_LIBRARY", "OFF")
		.define("OPUS_INSTALL_PKG_CONFIG_MODULE", "OFF")
		.define("OPUS_INSTALL_CMAKE_CONFIG_MODULE", "OFF")
		// The release C runtime in every profile, linked the same way as the Rust code: static
		// (/MT) with crt-static (.cargo/config.toml), so the exe needs no Visual C++ redistributable.
		// libopus's CMakeLists overwrites CMAKE_MSVC_RUNTIME_LIBRARY from its own
		// OPUS_STATIC_RUNTIME option, so that is the switch that actually counts.
		.define("OPUS_STATIC_RUNTIME", if crt_static() { "ON" } else { "OFF" })
		.define("CMAKE_MSVC_RUNTIME_LIBRARY", if crt_static() { "MultiThreaded" } else { "MultiThreadedDLL" })
		.profile("Release")
		.build();
	println!("cargo:rustc-link-search=native={}", out.join("lib").display());
	println!("cargo:rustc-link-lib=static=opus");
}

/// Whether the Rust code links the C runtime statically (`+crt-static`, set in .cargo/config.toml).
fn crt_static() -> bool {
	env::var("CARGO_CFG_TARGET_FEATURE").is_ok_and(|features| features.split(',').any(|f| f == "crt-static"))
}

fn main() {
	println!("cargo:rerun-if-changed=build.rs");
	println!("cargo:rerun-if-changed=backend");
	println!("cargo:rerun-if-changed=doc");
	println!("cargo:rerun-if-changed=po");
	println!("cargo:rerun-if-changed=assets/icon.ico");
	let commit = embed_commit_info("WHATSNAP");

	let target_dir = profile_dir().or_else(target_profile_dir).unwrap_or_else(|| {
		let root = env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
		Path::new(&root).join("target").join(env::var("PROFILE").unwrap_or_default())
	});
	build_libopus();
	build_mo_catalogs();
	build_language_table();
	build_backend(&target_dir);
	build_docs(&target_dir);
	// The rest is the installer, manifest and version resource of the Windows app.
	if !targets_windows() {
		return;
	}
	let root = env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
	let iss = target_dir.join("whatSnap.iss");
	if let Err(e) = configure_file(Path::new("packaging/whatSnap.iss.in"), &iss, &[("ROOT", &root)])
		.and_then(|()| add_utf8_bom(&iss))
	{
		println!("cargo:warning=Failed to configure the installer script: {e}");
	}

	if let Err(e) = embed_manifest("whatSnap") {
		println!("cargo:warning=Failed to embed manifest: {e}");
	}
	let version = env::var("CARGO_PKG_VERSION").unwrap_or_default();
	let dev_version = format!("{version} ({})", commit.short_hash);
	let version_info = VersionInfo {
		product_name: "whatSnap",
		company: "Aryan Choudhary",
		copyright: "Copyright © 2026 Aryan Choudhary",
		original_filename: "whatSnap.exe",
		product_version: commit.is_dev.then_some(dev_version.as_str()),
		icon: Some("assets/icon.ico"),
		..VersionInfo::default()
	};
	if let Err(e) = version_info.embed() {
		println!("cargo:warning=Failed to embed version info: {e}");
	}
}

/// Inno Setup only reads a script as UTF-8 when it starts with a byte order
/// mark. The template can't keep one (the repository's hooks strip it), so it
/// is added to the generated script, for the accented letters of the translated messages.
fn add_utf8_bom(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
	let text = std::fs::read_to_string(path)?;
	if !text.starts_with('\u{feff}') {
		std::fs::write(path, format!("\u{feff}{text}"))?;
	}
	Ok(())
}

/// The profile directory (target/release) found by walking up from OUT_DIR to the folder named
/// after the profile. shipfitter counts a fixed number of levels, which lands in target/release/build
/// with cargo's newer build/<package>/<hash>/out layout, so the Go backend ended up in the wrong place.
fn profile_dir() -> Option<PathBuf> {
	let profile = env::var("PROFILE").ok()?;
	let out_dir = PathBuf::from(env::var("OUT_DIR").ok()?);
	out_dir.ancestors().find(|dir| dir.file_name().is_some_and(|name| name == profile.as_str())).map(Path::to_path_buf)
}

fn targets_windows() -> bool {
	env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows")
}

fn build_backend(target_dir: &Path) {
	for var in ["GOFLAGS", "GOTOOLCHAIN", "CGO_ENABLED"] {
		println!("cargo:rerun-if-env-changed={var}");
	}
	let name = if targets_windows() { "backend.exe" } else { "backend" };
	let out_path: PathBuf = target_dir.join("backend").join(name);
	let _ = std::fs::create_dir_all(target_dir.join("backend"));
	let mut args = vec!["build".to_string(), "-o".to_string(), out_path.display().to_string()];
	if env::var("PROFILE").is_ok_and(|p| p == "release") {
		args.push("-ldflags=-s -w".to_string());
		args.push("-trimpath".to_string());
	}
	// Build for the Rust target, not the host, so a cross check (say from Linux) builds the
	// Windows backend instead of failing on its Windows-only imports.
	let mut go = Command::new("go");
	go.args(&args).current_dir("backend");
	if targets_windows() {
		go.env("GOOS", "windows");
	}
	match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
		Ok("x86_64") => go.env("GOARCH", "amd64"),
		Ok("aarch64") => go.env("GOARCH", "arm64"),
		Ok("x86") => go.env("GOARCH", "386"),
		_ => &mut go,
	};
	// A failed Go build fails the cargo build, so an old backend.exe never ships beside a new app.
	match go.status() {
		Ok(status) if !status.success() => panic!("go build failed with {status}"),
		Ok(_) => {}
		Err(e) => panic!("couldn't run go build (is Go installed and on PATH?): {e}"),
	}
}

fn build_docs(target_dir: &Path) {
	let page = Page { title: "whatSnap User Manual", ..Page::default() };
	if let Err(e) = convert(Path::new("doc/readme.md"), &target_dir.join("readme.html"), &page) {
		println!("cargo:warning=Failed to generate the readme: {e}");
	}
}

fn build_mo_catalogs() {
	let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
	let patois_entries: &[(&str, &str)] = &[
		("%d hour\0%d hours", "%d jam"),
		("%d minute\0%d minutes", "%d menit"),
		("%d second\0%d seconds", "%d detik"),
		("%s Update", "Pembaruan %s"),
		("&Alt", "&Alt"),
		("&Clear", "&Hapus"),
		("&Clear Shortcut", "&Hapus Pintasan"),
		("&Cmd", "&Cmd"),
		("&Ctrl", "&Ctrl"),
		("&Key:", "&Tombol:"),
		("&No", "&Tidak"),
		("&Option", "&Option"),
		("&Reset to Default", "&Kembalikan ke Bawaan"),
		("&Set Shortcut...", "&Atur Pintasan..."),
		("&Shift", "&Shift"),
		("&Shortcuts:", "&Pintasan:"),
		("&Win", "&Win"),
		("&Yes", "&Ya"),
		("'{}' is already assigned to '{}'. Reassign it to '{}'?", "'{}' sudah dipakai untuk '{}'. Alihkan ke '{}'?"),
		("A new version of %s is available. Here's what's new:", "Versi baru %s sudah tersedia. Berikut pembaruannya:"),
		(
			"A system-wide shortcut needs Ctrl, Alt, or Win, or it would take that key from every other program.",
			"Pintasan global memerlukan Ctrl, Alt, atau Win agar tidak mengambil tombol tersebut dari program lain.",
		),
		("Cancel", "Batal"),
		("Checking for updates...", "Memeriksa pembaruan..."),
		("Configure shortcut for {}:", "Atur pintasan untuk {}:"),
		("Could not reach the update server: %s", "Tidak dapat menghubungi server pembaruan: %s"),
		("Current version is not a valid semver.", "Versi saat ini bukan format semver yang valid."),
		("Customize Keyboard Shortcuts", "Sesuaikan Pintasan Keyboard"),
		("Detected: (none)", "Terdeteksi: (tidak ada)"),
		("Detected: {}", "Terdeteksi: {}"),
		("Downloading update...", "Mengunduh pembaruan..."),
		("Error", "Kesalahan"),
		("Failed to create file", "Gagal membuat file"),
		("Failed to create private download directory", "Gagal membuat folder unduhan"),
		("Failed to determine exe path", "Gagal menentukan lokasi aplikasi"),
		("Failed to get current exe path", "Gagal membaca lokasi aplikasi saat ini"),
		("Failed to get exe directory", "Gagal membaca folder aplikasi"),
		("Failed to launch update script", "Gagal menjalankan skrip pembaruan"),
		("Failed to parse release JSON", "Gagal membaca data rilis"),
		("Failed to read file for verification", "Gagal membaca file untuk verifikasi"),
		("Failed to read signature", "Gagal membaca tanda tangan digital"),
		("Failed to rename verified file", "Gagal mengganti nama file terverifikasi"),
		("Failed to write file", "Gagal menulis file"),
		("Info", "Info"),
		("Invalid public key", "Kunci publik tidak valid"),
		("Invalid signature", "Tanda tangan digital tidak valid"),
		(
			"Latest release does not include downloadable assets.",
			"Rilis terbaru tidak menyertakan file yang dapat diunduh.",
		),
		("Latest release tag is not a valid semver.", "Tag rilis terbaru bukan format semver yang valid."),
		("No key detected", "Tidak ada tombol terdeteksi"),
		("No release notes provided.", "Tidak ada catatan rilis."),
		("No updates available.", "Tidak ada pembaruan."),
		("No updates available. Latest version: %s", "Sudah versi terbaru: %s"),
		("None", "Tidak ada"),
		("OK", "Oke"),
		("Preparing update...", "Menyiapkan pembaruan..."),
		("Reset &All to Defaults", "Kembalikan &Semua ke Bawaan"),
		("Reset Shortcuts", "Kembalikan Pintasan"),
		(
			"Reset all shortcuts in this tab to their default values?",
			"Kembalikan semua pintasan di tab ini ke pengaturan bawaan?",
		),
		("Reset all shortcuts to their default values?", "Kembalikan semua pintasan ke pengaturan bawaan?"),
		("Security Error", "Kesalahan Keamanan"),
		(
			"Security verification failed. The update might have been tampered with: %s",
			"Verifikasi keamanan gagal. File pembaruan mungkin telah diubah: %s",
		),
		("Set Shortcut for {}", "Atur Pintasan untuk {}"),
		("Shortcut Conflict", "Pintasan Bentrok"),
		("Shortcut Not Allowed", "Pintasan Tidak Diizinkan"),
		("Signature verification failed", "Verifikasi tanda tangan digital gagal"),
		("The update server returned HTTP error %s.", "Server pembaruan mengembalikan kesalahan HTTP %s."),
		(
			"Tip: click in the key field and press the key combination you want.",
			"Tips: klik kolom tombol lalu tekan kombinasi tombol yang diinginkan.",
		),
		("Update Ready", "Pembaruan Siap"),
		("Update cancelled.", "Pembaruan dibatalkan."),
		(
			"Update is available but no matching download asset or signature was found.",
			"Pembaruan tersedia, tetapi file unduhan atau tanda tangan yang cocok tidak ditemukan.",
		),
		("Update to %s", "Perbarui ke %s"),
		("{} (not on this keyboard layout)", "{} (tidak ada di tata letak keyboard ini)"),
	];
	let patois_mo = build_mo_bytes(patois_entries, ONE_FORM);
	write_patois_catalog("id", &patois_mo);

	let wxstd_entries: &[(&str, &str)] = &[
		("&Apply", "Ter&apkan"),
		("&Cancel", "&Batal"),
		("&Clear", "&Hapus"),
		("&Close", "&Tutup"),
		("&Copy", "&Salin"),
		("&Delete", "&Hapus"),
		("&Details", "&Detail"),
		("&Help", "&Bantuan"),
		("&No", "&Tidak"),
		("&OK", "&Oke"),
		("&Open", "&Buka"),
		("&Paste", "&Tempel"),
		("&Redo", "&Ulangi"),
		("&Save", "&Simpan"),
		("&Undo", "&Urungkan"),
		("&Yes", "&Ya"),
		("All files (*)|*", "Semua file (*)|*"),
		("All files (*.*)|*.*", "Semua file (*.*)|*.*"),
		("All files (%s)|%s", "Semua file (%s)|%s"),
		("Apply", "Terapkan"),
		("Cancel", "Batal"),
		("Choose a directory", "Pilih folder"),
		("Choose a file", "Pilih file"),
		("Clear", "Hapus"),
		("Close", "Tutup"),
		("Cu&t", "Po&tong"),
		("Elapsed time:", "Waktu berlalu:"),
		("Elapsed time : ", "Waktu berlalu : "),
		("Error", "Kesalahan"),
		("Estimated time:", "Perkiraan waktu:"),
		("Estimated time : ", "Perkiraan waktu : "),
		("Help", "Bantuan"),
		("Hide details", "Sembunyikan detail"),
		("Information", "Informasi"),
		("No", "Tidak"),
		("OK", "Oke"),
		("Open", "Buka"),
		("Open file", "Buka file"),
		("Please wait...", "Mohon tunggu..."),
		("Remaining time:", "Waktu tersisa:"),
		("Remaining time : ", "Waktu tersisa : "),
		("Save", "Simpan"),
		("Save file", "Simpan file"),
		("Searching...", "Mencari..."),
		("Select &All", "Pilih &Semua"),
		("Show details", "Tampilkan detail"),
		("Warning", "Peringatan"),
		("Working...", "Memproses..."),
		("Yes", "Ya"),
	];
	let wxstd_mo = build_mo_bytes(wxstd_entries, ONE_FORM);
	std::fs::write(out_dir.join("wxstd_id.mo"), wxstd_mo).expect("write wxstd_id.mo");

	let patois_it_entries: &[(&str, &str)] = &[
		("%d hour\0%d hours", "%d ora\0%d ore"),
		("%d minute\0%d minutes", "%d minuto\0%d minuti"),
		("%d second\0%d seconds", "%d secondo\0%d secondi"),
		("%s Update", "Aggiornamento di %s"),
		("&Alt", "&Alt"),
		("&Clear", "Ca&ncella"),
		("&Clear Shortcut", "Ca&ncella scorciatoia"),
		("&Cmd", "&Cmd"),
		("&Ctrl", "&Ctrl"),
		("&Key:", "&Tasto:"),
		("&No", "&No"),
		("&Option", "&Option"),
		("&Reset to Default", "&Ripristina predefinita"),
		("&Set Shortcut...", "&Imposta scorciatoia..."),
		("&Shift", "&Maiusc"),
		("&Shortcuts:", "&Scorciatoie:"),
		("&Win", "&Win"),
		("&Yes", "&Sì"),
		("'{}' is already assigned to '{}'. Reassign it to '{}'?", "'{}' è già assegnato a '{}'. Assegnarlo a '{}'?"),
		(
			"A new version of %s is available. Here's what's new:",
			"È disponibile una nuova versione di %s. Ecco le novità:",
		),
		(
			"A system-wide shortcut needs Ctrl, Alt, or Win, or it would take that key from every other program.",
			"Una scorciatoia valida in tutto il sistema deve usare Ctrl, Alt o Win, altrimenti toglierebbe quel tasto a tutti gli altri programmi.",
		),
		("Cancel", "Annulla"),
		("Checking for updates...", "Ricerca aggiornamenti in corso..."),
		("Configure shortcut for {}:", "Configura la scorciatoia per {}:"),
		("Could not reach the update server: %s", "Impossibile raggiungere il server degli aggiornamenti: %s"),
		("Current version is not a valid semver.", "Il numero della versione attuale non è valido."),
		("Customize Keyboard Shortcuts", "Personalizza scorciatoie da tastiera"),
		("Detected: (none)", "Rilevato: (nessuno)"),
		("Detected: {}", "Rilevato: {}"),
		("Downloading update...", "Download dell'aggiornamento in corso..."),
		("Error", "Errore"),
		("Failed to create file", "Impossibile creare il file"),
		("Failed to create private download directory", "Impossibile creare la cartella per il download"),
		("Failed to determine exe path", "Impossibile trovare il percorso del programma"),
		("Failed to get current exe path", "Impossibile leggere il percorso del programma"),
		("Failed to get exe directory", "Impossibile leggere la cartella del programma"),
		("Failed to launch update script", "Impossibile avviare lo script di aggiornamento"),
		("Failed to parse release JSON", "Impossibile leggere i dati della versione"),
		("Failed to read file for verification", "Impossibile leggere il file da verificare"),
		("Failed to read signature", "Impossibile leggere la firma digitale"),
		("Failed to rename verified file", "Impossibile rinominare il file verificato"),
		("Failed to write file", "Impossibile scrivere il file"),
		("Info", "Informazioni"),
		("Invalid public key", "Chiave pubblica non valida"),
		("Invalid signature", "Firma digitale non valida"),
		("Latest release does not include downloadable assets.", "L'ultima versione non contiene file da scaricare."),
		("Latest release tag is not a valid semver.", "Il numero dell'ultima versione non è valido."),
		("No key detected", "Nessun tasto rilevato"),
		("No release notes provided.", "Nessuna nota di versione."),
		("No updates available.", "Nessun aggiornamento disponibile."),
		("No updates available. Latest version: %s", "Nessun aggiornamento disponibile. Ultima versione: %s"),
		("None", "Nessuna"),
		("OK", "OK"),
		("Preparing update...", "Preparazione dell'aggiornamento..."),
		("Reset &All to Defaults", "Ripristina &tutte le predefinite"),
		("Reset Shortcuts", "Ripristina scorciatoie"),
		(
			"Reset all shortcuts in this tab to their default values?",
			"Ripristinare i valori predefiniti di tutte le scorciatoie di questa scheda?",
		),
		("Reset all shortcuts to their default values?", "Ripristinare i valori predefiniti di tutte le scorciatoie?"),
		("Security Error", "Errore di sicurezza"),
		(
			"Security verification failed. The update might have been tampered with: %s",
			"Verifica di sicurezza non riuscita. L'aggiornamento potrebbe essere stato manomesso: %s",
		),
		("Set Shortcut for {}", "Imposta la scorciatoia per {}"),
		("Shortcut Conflict", "Scorciatoia già in uso"),
		("Shortcut Not Allowed", "Scorciatoia non consentita"),
		("Signature verification failed", "Verifica della firma digitale non riuscita"),
		("The update server returned HTTP error %s.", "Il server degli aggiornamenti ha restituito l'errore HTTP %s."),
		(
			"Tip: click in the key field and press the key combination you want.",
			"Suggerimento: fai clic nel campo del tasto e premi la combinazione che vuoi.",
		),
		("Update Ready", "Aggiornamento pronto"),
		("Update cancelled.", "Aggiornamento annullato."),
		(
			"Update is available but no matching download asset or signature was found.",
			"C'è un aggiornamento, ma non è stato trovato il file da scaricare o la sua firma.",
		),
		("Update to %s", "Aggiorna alla versione %s"),
		("{} (not on this keyboard layout)", "{} (non presente in questo layout di tastiera)"),
	];
	let patois_it_mo = build_mo_bytes(patois_it_entries, SINGULAR_AND_PLURAL);
	write_patois_catalog("it", &patois_it_mo);

	let wxstd_it_entries: &[(&str, &str)] = &[
		("&Apply", "&Applica"),
		("&Cancel", "&Annulla"),
		("&Clear", "&Cancella"),
		("&Close", "&Chiudi"),
		("&Copy", "&Copia"),
		("&Delete", "&Elimina"),
		("&Details", "&Dettagli"),
		("&Help", "&Guida"),
		("&No", "&No"),
		("&OK", "&OK"),
		("&Open", "A&pri"),
		("&Paste", "&Incolla"),
		("&Redo", "&Ripeti"),
		("&Save", "&Salva"),
		("&Undo", "&Annulla"),
		("&Yes", "&Sì"),
		("All files (*)|*", "Tutti i file (*)|*"),
		("All files (*.*)|*.*", "Tutti i file (*.*)|*.*"),
		("All files (%s)|%s", "Tutti i file (%s)|%s"),
		("Apply", "Applica"),
		("Cancel", "Annulla"),
		("Choose a directory", "Scegli una cartella"),
		("Choose a file", "Scegli un file"),
		("Clear", "Cancella"),
		("Close", "Chiudi"),
		("Cu&t", "&Taglia"),
		("Elapsed time:", "Tempo trascorso:"),
		("Elapsed time : ", "Tempo trascorso : "),
		("Error", "Errore"),
		("Estimated time:", "Tempo stimato:"),
		("Estimated time : ", "Tempo stimato : "),
		("Help", "Guida"),
		("Hide details", "Nascondi dettagli"),
		("Information", "Informazioni"),
		("No", "No"),
		("OK", "OK"),
		("Open", "Apri"),
		("Open file", "Apri file"),
		("Please wait...", "Attendere..."),
		("Remaining time:", "Tempo rimanente:"),
		("Remaining time : ", "Tempo rimanente : "),
		("Save", "Salva"),
		("Save file", "Salva file"),
		("Searching...", "Ricerca in corso..."),
		("Select &All", "Seleziona &tutto"),
		("Show details", "Mostra dettagli"),
		("Warning", "Attenzione"),
		("Working...", "Elaborazione in corso..."),
		("Yes", "Sì"),
	];
	let wxstd_it_mo = build_mo_bytes(wxstd_it_entries, SINGULAR_AND_PLURAL);
	std::fs::write(out_dir.join("wxstd_it.mo"), wxstd_it_mo).expect("write wxstd_it.mo");

	let patois_nl_entries: &[(&str, &str)] = &[
		("%d hour\0%d hours", "%d uur\0%d uur"),
		("%d minute\0%d minutes", "%d minuut\0%d minuten"),
		("%d second\0%d seconds", "%d seconde\0%d seconden"),
		("%s Update", "Update van %s"),
		("&Alt", "&Alt"),
		("&Clear", "&Wissen"),
		("&Clear Shortcut", "Sneltoets &wissen"),
		("&Cmd", "&Cmd"),
		("&Ctrl", "&Ctrl"),
		("&Key:", "&Toets:"),
		("&No", "&Nee"),
		("&Option", "&Option"),
		("&Reset to Default", "Standaard &herstellen"),
		("&Set Shortcut...", "Sneltoets &instellen..."),
		("&Shift", "&Shift"),
		("&Shortcuts:", "&Sneltoetsen:"),
		("&Win", "&Win"),
		("&Yes", "&Ja"),
		(
			"'{}' is already assigned to '{}'. Reassign it to '{}'?",
			"'{}' is al toegewezen aan '{}'. Toewijzen aan '{}'?",
		),
		(
			"A new version of %s is available. Here's what's new:",
			"Er is een nieuwe versie van %s beschikbaar. Dit is er nieuw:",
		),
		(
			"A system-wide shortcut needs Ctrl, Alt, or Win, or it would take that key from every other program.",
			"Een sneltoets voor het hele systeem moet Ctrl, Alt of Win bevatten, anders werkt die toets in geen enkel ander programma meer.",
		),
		("Cancel", "Annuleren"),
		("Checking for updates...", "Controleren op updates..."),
		("Configure shortcut for {}:", "Sneltoets voor {} instellen:"),
		("Could not reach the update server: %s", "Kan de updateserver niet bereiken: %s"),
		("Current version is not a valid semver.", "Het nummer van de huidige versie is ongeldig."),
		("Customize Keyboard Shortcuts", "Sneltoetsen aanpassen"),
		("Detected: (none)", "Herkend: (geen)"),
		("Detected: {}", "Herkend: {}"),
		("Downloading update...", "Update downloaden..."),
		("Error", "Fout"),
		("Failed to create file", "Kan bestand niet maken"),
		("Failed to create private download directory", "Kan de downloadmap niet maken"),
		("Failed to determine exe path", "Kan de locatie van het programma niet bepalen"),
		("Failed to get current exe path", "Kan de locatie van het programma niet lezen"),
		("Failed to get exe directory", "Kan de map van het programma niet lezen"),
		("Failed to launch update script", "Kan het updatescript niet starten"),
		("Failed to parse release JSON", "Kan de versiegegevens niet lezen"),
		("Failed to read file for verification", "Kan het te controleren bestand niet lezen"),
		("Failed to read signature", "Kan de digitale handtekening niet lezen"),
		("Failed to rename verified file", "Kan de naam van het gecontroleerde bestand niet wijzigen"),
		("Failed to write file", "Kan bestand niet schrijven"),
		("Info", "Info"),
		("Invalid public key", "Ongeldige openbare sleutel"),
		("Invalid signature", "Ongeldige digitale handtekening"),
		(
			"Latest release does not include downloadable assets.",
			"De nieuwste versie bevat geen bestanden om te downloaden.",
		),
		("Latest release tag is not a valid semver.", "Het nummer van de nieuwste versie is ongeldig."),
		("No key detected", "Geen toets herkend"),
		("No release notes provided.", "Geen informatie over deze versie."),
		("No updates available.", "Geen updates beschikbaar."),
		("No updates available. Latest version: %s", "Geen updates beschikbaar. Nieuwste versie: %s"),
		("None", "Geen"),
		("OK", "OK"),
		("Preparing update...", "Update voorbereiden..."),
		("Reset &All to Defaults", "&Alle standaarden herstellen"),
		("Reset Shortcuts", "Sneltoetsen herstellen"),
		(
			"Reset all shortcuts in this tab to their default values?",
			"De standaardwaarden van alle sneltoetsen op dit tabblad herstellen?",
		),
		("Reset all shortcuts to their default values?", "De standaardwaarden van alle sneltoetsen herstellen?"),
		("Security Error", "Beveiligingsfout"),
		(
			"Security verification failed. The update might have been tampered with: %s",
			"Beveiligingscontrole mislukt. Er is mogelijk met de update geknoeid: %s",
		),
		("Set Shortcut for {}", "Sneltoets voor {} instellen"),
		("Shortcut Conflict", "Sneltoets al in gebruik"),
		("Shortcut Not Allowed", "Sneltoets niet toegestaan"),
		("Signature verification failed", "Controle van de digitale handtekening mislukt"),
		("The update server returned HTTP error %s.", "De updateserver gaf HTTP-fout %s."),
		(
			"Tip: click in the key field and press the key combination you want.",
			"Tip: klik in het toetsveld en druk op de gewenste toetscombinatie.",
		),
		("Update Ready", "Update klaar"),
		("Update cancelled.", "Update geannuleerd."),
		(
			"Update is available but no matching download asset or signature was found.",
			"Er is een update beschikbaar, maar er is geen passend downloadbestand of geen handtekening gevonden.",
		),
		("Update to %s", "Bijwerken naar %s"),
		("{} (not on this keyboard layout)", "{} (niet op deze toetsenbordindeling)"),
	];
	let patois_nl_mo = build_mo_bytes(patois_nl_entries, SINGULAR_AND_PLURAL);
	write_patois_catalog("nl", &patois_nl_mo);

	let wxstd_nl_entries: &[(&str, &str)] = &[
		("&Apply", "&Toepassen"),
		("&Cancel", "&Annuleren"),
		("&Clear", "&Wissen"),
		("&Close", "&Sluiten"),
		("&Copy", "&Kopiëren"),
		("&Delete", "&Verwijderen"),
		("&Details", "&Details"),
		("&Help", "&Help"),
		("&No", "&Nee"),
		("&OK", "&OK"),
		("&Open", "&Openen"),
		("&Paste", "&Plakken"),
		("&Redo", "Op&nieuw"),
		("&Save", "Op&slaan"),
		("&Undo", "&Ongedaan maken"),
		("&Yes", "&Ja"),
		("All files (*)|*", "Alle bestanden (*)|*"),
		("All files (*.*)|*.*", "Alle bestanden (*.*)|*.*"),
		("All files (%s)|%s", "Alle bestanden (%s)|%s"),
		("Apply", "Toepassen"),
		("Cancel", "Annuleren"),
		("Choose a directory", "Kies een map"),
		("Choose a file", "Kies een bestand"),
		("Clear", "Wissen"),
		("Close", "Sluiten"),
		("Cu&t", "K&nippen"),
		("Elapsed time:", "Verstreken tijd:"),
		("Elapsed time : ", "Verstreken tijd : "),
		("Error", "Fout"),
		("Estimated time:", "Geschatte tijd:"),
		("Estimated time : ", "Geschatte tijd : "),
		("Help", "Help"),
		("Hide details", "Details verbergen"),
		("Information", "Informatie"),
		("No", "Nee"),
		("OK", "OK"),
		("Open", "Openen"),
		("Open file", "Bestand openen"),
		("Please wait...", "Even geduld..."),
		("Remaining time:", "Resterende tijd:"),
		("Remaining time : ", "Resterende tijd : "),
		("Save", "Opslaan"),
		("Save file", "Bestand opslaan"),
		("Searching...", "Zoeken..."),
		("Select &All", "&Alles selecteren"),
		("Show details", "Details tonen"),
		("Warning", "Waarschuwing"),
		("Working...", "Bezig..."),
		("Yes", "Ja"),
	];
	let wxstd_nl_mo = build_mo_bytes(wxstd_nl_entries, SINGULAR_AND_PLURAL);
	std::fs::write(out_dir.join("wxstd_nl.mo"), wxstd_nl_mo).expect("write wxstd_nl.mo");

	let patois_ar_entries: &[(&str, &str)] = &[
		("%d hour\0%d hours", "%d ساعة\0ساعة واحدة\0ساعتان\0%d ساعات\0%d ساعة\0%d ساعة"),
		("%d minute\0%d minutes", "%d دقيقة\0دقيقة واحدة\0دقيقتان\0%d دقائق\0%d دقيقة\0%d دقيقة"),
		("%d second\0%d seconds", "%d ثانية\0ثانية واحدة\0ثانيتان\0%d ثوانٍ\0%d ثانية\0%d ثانية"),
		("%s Update", "تحديث %s"),
		("&Alt", "&Alt"),
		("&Clear", "&مسح"),
		("&Clear Shortcut", "&مسح الاختصار"),
		("&Cmd", "&Cmd"),
		("&Ctrl", "&Ctrl"),
		("&Key:", "&مفتاح:"),
		("&No", "&لا"),
		("&Option", "&Option"),
		("&Reset to Default", "&إعادة التعيين إلى الافتراضي"),
		("&Set Shortcut...", "&تعيين الاختصار..."),
		("&Shift", "&Shift"),
		("&Shortcuts:", "&الاختصارات:"),
		("&Win", "&Win"),
		("&Yes", "&نعم"),
		(
			"'{}' is already assigned to '{}'. Reassign it to '{}'?",
			"تم تعيين ' {} ' بالفعل إلى ' {} '. هل تريد إعادة تعيينه إلى \"{}\"؟",
		),
		("A new version of %s is available. Here's what's new:", "يتوفر إصدار جديد من %s. إليك ما هو الجديد:"),
		(
			"A system-wide shortcut needs Ctrl, Alt, or Win, or it would take that key from every other program.",
			"يحتاج الاختصار على مستوى النظام إلى Ctrl أو Alt أو Win، وإلا فإنه سيأخذ هذا المفتاح من كل برنامج آخر.",
		),
		("Cancel", "إلغاء"),
		("Checking for updates...", "جارٍ التحقق من وجود تحديثات..."),
		("Configure shortcut for {}:", "تكوين الاختصار لـ {}:"),
		("Could not reach the update server: %s", "تعذر الوصول إلى خادم التحديث: %s"),
		("Current version is not a valid semver.", "رقم الإصدار الحالي غير صالح."),
		("Customize Keyboard Shortcuts", "تخصيص اختصارات لوحة المفاتيح"),
		("Detected: (none)", "تم الكشف: (لا يوجد)"),
		("Detected: {}", "تم الكشف: {}"),
		("Downloading update...", "جارٍ تنزيل التحديث..."),
		("Error", "خطأ"),
		("Failed to create file", "فشل في إنشاء الملف"),
		("Failed to create private download directory", "فشل في إنشاء دليل التنزيل الخاص"),
		("Failed to determine exe path", "فشل في تحديد مسار exe"),
		("Failed to get current exe path", "فشل في الحصول على مسار exe الحالي"),
		("Failed to get exe directory", "فشل في الحصول على دليل exe"),
		("Failed to launch update script", "فشل في تشغيل البرنامج النصي للتحديث"),
		("Failed to parse release JSON", "فشل تحليل الإصدار JSON"),
		("Failed to read file for verification", "فشل في قراءة الملف للتحقق"),
		("Failed to read signature", "فشل في قراءة التوقيع"),
		("Failed to rename verified file", "فشلت إعادة تسمية الملف الذي تم التحقق منه"),
		("Failed to write file", "فشل في كتابة الملف"),
		("Info", "معلومات"),
		("Invalid public key", "المفتاح العام غير صالح"),
		("Invalid signature", "توقيع غير صالح"),
		("Latest release does not include downloadable assets.", "الإصدار الأخير لا يتضمن الأصول القابلة للتنزيل."),
		("Latest release tag is not a valid semver.", "رقم أحدث إصدار غير صالح."),
		("No key detected", "لم يتم اكتشاف أي مفتاح"),
		("No release notes provided.", "لم يتم توفير ملاحظات الإصدار."),
		("No updates available.", "لا توجد تحديثات متاحة."),
		("No updates available. Latest version: %s", "لا توجد تحديثات متاحة. أحدث إصدار: %s"),
		("None", "بلا"),
		("OK", "موافق"),
		("Preparing update...", "جارٍ تحضير التحديث..."),
		("Reset &All to Defaults", "&إعادة تعيين الكل إلى الإعدادات الافتراضية"),
		("Reset Shortcuts", "إعادة تعيين الاختصارات"),
		(
			"Reset all shortcuts in this tab to their default values?",
			"هل تريد إعادة تعيين جميع الاختصارات في علامة التبويب هذه إلى قيمها الافتراضية؟",
		),
		("Reset all shortcuts to their default values?", "هل تريد إعادة تعيين جميع الاختصارات إلى قيمها الافتراضية؟"),
		("Security Error", "خطأ أمني"),
		(
			"Security verification failed. The update might have been tampered with: %s",
			"فشل التحقق من الأمان. ربما تم العبث بالتحديث: %s",
		),
		("Set Shortcut for {}", "تعيين اختصار لـ {}"),
		("Shortcut Conflict", "تعارض الاختصارات"),
		("Shortcut Not Allowed", "الاختصار غير مسموح به"),
		("Signature verification failed", "فشل التحقق من التوقيع"),
		("The update server returned HTTP error %s.", "أرجع خادم التحديث الخطأ HTTP  %s."),
		(
			"Tip: click in the key field and press the key combination you want.",
			"نصيحة: انقر في حقل المفتاح واضغط على مجموعة المفاتيح التي تريدها.",
		),
		("Update Ready", "التحديث جاهز"),
		("Update cancelled.", "تم إلغاء التحديث."),
		(
			"Update is available but no matching download asset or signature was found.",
			"التحديث متاح ولكن لم يتم العثور على أصول التنزيل أو التوقيع المطابق.",
		),
		("Update to %s", "التحديث إلى %s"),
		("{} (not on this keyboard layout)", "{} (غير موجود في تخطيط لوحة المفاتيح هذا)"),
	];
	let patois_ar_mo = build_mo_bytes(patois_ar_entries, ARABIC_PLURALS);
	write_patois_catalog("ar", &patois_ar_mo);

	let wxstd_ar_entries: &[(&str, &str)] = &[
		("&Apply", "&تطبيق"),
		("&Cancel", "&إلغاء"),
		("&Clear", "&مسح"),
		("&Close", "&إغلاق"),
		("&Copy", "&نسخ"),
		("&Delete", "&حذف"),
		("&Details", "&التفاصيل"),
		("&Help", "&مساعدة"),
		("&No", "&لا"),
		("&OK", "&موافق"),
		("&Open", "&فتح"),
		("&Paste", "&لصق"),
		("&Redo", "&إعادة"),
		("&Save", "&حفظ"),
		("&Undo", "&تراجع"),
		("&Yes", "&نعم"),
		("All files (*)|*", "كل الملفات (*)|*"),
		("All files (*.*)|*.*", "كل الملفات (*.*)|*.*"),
		("All files (%s)|%s", "كل الملفات (%s)|%s"),
		("Apply", "تطبيق"),
		("Cancel", "إلغاء"),
		("Choose a directory", "اختر دليلاً"),
		("Choose a file", "اختر ملفًا"),
		("Clear", "مسح"),
		("Close", "إغلاق"),
		("Cu&t", "ق&ص"),
		("Elapsed time:", "الوقت المنقضي:"),
		("Elapsed time : ", "الوقت المنقضي: "),
		("Error", "خطأ"),
		("Estimated time:", "الوقت المقدر:"),
		("Estimated time : ", "الوقت المقدر : "),
		("Help", "مساعدة"),
		("Hide details", "إخفاء التفاصيل"),
		("Information", "معلومات"),
		("No", "لا"),
		("OK", "موافق"),
		("Open", "فتح"),
		("Open file", "افتح الملف"),
		("Please wait...", "انتظر من فضلك..."),
		("Remaining time:", "الوقت المتبقي:"),
		("Remaining time : ", "الوقت المتبقي : "),
		("Save", "حفظ"),
		("Save file", "احفظ الملف"),
		("Searching...", "جارٍ البحث..."),
		("Select &All", "&حدد الكل"),
		("Show details", "إظهار التفاصيل"),
		("Warning", "تحذير"),
		("Working...", "عمل..."),
		("Yes", "نعم"),
	];
	let wxstd_ar_mo = build_mo_bytes(wxstd_ar_entries, ARABIC_PLURALS);
	std::fs::write(out_dir.join("wxstd_ar.mo"), wxstd_ar_mo).expect("write wxstd_ar.mo");

	let patois_fr_entries: &[(&str, &str)] = &[
		("%d hour\0%d hours", "%d heure\0%d heures"),
		("%d minute\0%d minutes", "%d minute\0%d minutes"),
		("%d second\0%d seconds", "%d seconde\0%d secondes"),
		("%s Update", "Mise à jour de %s"),
		("&Alt", "&Alt"),
		("&Clear", "&Effacer"),
		("&Clear Shortcut", "&Effacer le raccourci"),
		("&Cmd", "&Cmd"),
		("&Ctrl", "&Ctrl"),
		("&Key:", "&Touche :"),
		("&No", "&Non"),
		("&Option", "&Option"),
		("&Reset to Default", "&Rétablir la valeur par défaut"),
		("&Set Shortcut...", "&Définir le raccourci..."),
		("&Shift", "&Maj"),
		("&Shortcuts:", "&Raccourcis :"),
		("&Win", "&Win"),
		("&Yes", "&Oui"),
		(
			"'{}' is already assigned to '{}'. Reassign it to '{}'?",
			"« {} » est déjà attribué à « {} ». L'attribuer à « {} » ?",
		),
		(
			"A new version of %s is available. Here's what's new:",
			"Une nouvelle version de %s est disponible. Voici les nouveautés :",
		),
		(
			"A system-wide shortcut needs Ctrl, Alt, or Win, or it would take that key from every other program.",
			"Un raccourci global doit utiliser Ctrl, Alt ou Win, sinon il priverait tous les autres programmes de cette touche.",
		),
		("Cancel", "Annuler"),
		("Checking for updates...", "Recherche de mises à jour..."),
		("Configure shortcut for {}:", "Configurer le raccourci pour {} :"),
		("Could not reach the update server: %s", "Impossible de joindre le serveur de mises à jour : %s"),
		("Current version is not a valid semver.", "Le numéro de la version actuelle n'est pas valide."),
		("Customize Keyboard Shortcuts", "Personnaliser les raccourcis clavier"),
		("Detected: (none)", "Détecté : (aucun)"),
		("Detected: {}", "Détecté : {}"),
		("Downloading update...", "Téléchargement de la mise à jour..."),
		("Error", "Erreur"),
		("Failed to create file", "Impossible de créer le fichier"),
		("Failed to create private download directory", "Impossible de créer le dossier de téléchargement"),
		("Failed to determine exe path", "Impossible de déterminer le chemin du programme"),
		("Failed to get current exe path", "Impossible d'obtenir le chemin du programme"),
		("Failed to get exe directory", "Impossible d'obtenir le dossier du programme"),
		("Failed to launch update script", "Impossible de lancer le script de mise à jour"),
		("Failed to parse release JSON", "Impossible de lire les données de la version"),
		("Failed to read file for verification", "Impossible de lire le fichier à vérifier"),
		("Failed to read signature", "Impossible de lire la signature"),
		("Failed to rename verified file", "Impossible de renommer le fichier vérifié"),
		("Failed to write file", "Impossible d'écrire le fichier"),
		("Info", "Informations"),
		("Invalid public key", "Clé publique non valide"),
		("Invalid signature", "Signature non valide"),
		(
			"Latest release does not include downloadable assets.",
			"La dernière version ne contient aucun fichier à télécharger.",
		),
		("Latest release tag is not a valid semver.", "Le numéro de la dernière version n'est pas valide."),
		("No key detected", "Aucune touche détectée"),
		("No release notes provided.", "Aucune note de version."),
		("No updates available.", "Aucune mise à jour disponible."),
		("No updates available. Latest version: %s", "Aucune mise à jour disponible. Dernière version : %s"),
		("None", "Aucun"),
		("OK", "OK"),
		("Preparing update...", "Préparation de la mise à jour..."),
		("Reset &All to Defaults", "&Tout rétablir par défaut"),
		("Reset Shortcuts", "Réinitialiser les raccourcis"),
		(
			"Reset all shortcuts in this tab to their default values?",
			"Rétablir les valeurs par défaut de tous les raccourcis de cet onglet ?",
		),
		("Reset all shortcuts to their default values?", "Rétablir les valeurs par défaut de tous les raccourcis ?"),
		("Security Error", "Erreur de sécurité"),
		(
			"Security verification failed. The update might have been tampered with: %s",
			"Échec de la vérification de sécurité. La mise à jour a peut-être été altérée : %s",
		),
		("Set Shortcut for {}", "Définir le raccourci pour {}"),
		("Shortcut Conflict", "Raccourci déjà utilisé"),
		("Shortcut Not Allowed", "Raccourci non autorisé"),
		("Signature verification failed", "Échec de la vérification de la signature"),
		("The update server returned HTTP error %s.", "Le serveur de mises à jour a renvoyé l'erreur HTTP %s."),
		(
			"Tip: click in the key field and press the key combination you want.",
			"Astuce : cliquez dans le champ de la touche et appuyez sur la combinaison de touches souhaitée.",
		),
		("Update Ready", "Mise à jour prête"),
		("Update cancelled.", "Mise à jour annulée."),
		(
			"Update is available but no matching download asset or signature was found.",
			"Une mise à jour est disponible, mais le fichier à télécharger ou sa signature est introuvable.",
		),
		("Update to %s", "Mettre à jour vers la version %s"),
		("{} (not on this keyboard layout)", "{} (absent de cette disposition de clavier)"),
	];
	let patois_fr_mo = build_mo_bytes(patois_fr_entries, FRENCH_PLURALS);
	write_patois_catalog("fr", &patois_fr_mo);

	let wxstd_fr_entries: &[(&str, &str)] = &[
		("&Apply", "&Appliquer"),
		("&Cancel", "&Annuler"),
		("&Clear", "&Effacer"),
		("&Close", "&Fermer"),
		("&Copy", "&Copier"),
		("&Delete", "&Supprimer"),
		("&Details", "&Détails"),
		("&Help", "&Aide"),
		("&No", "&Non"),
		("&OK", "&OK"),
		("&Open", "&Ouvrir"),
		("&Paste", "C&oller"),
		("&Redo", "&Rétablir"),
		("&Save", "&Enregistrer"),
		("&Undo", "&Annuler"),
		("&Yes", "&Oui"),
		("All files (*)|*", "Tous les fichiers (*)|*"),
		("All files (*.*)|*.*", "Tous les fichiers (*.*)|*.*"),
		("All files (%s)|%s", "Tous les fichiers (%s)|%s"),
		("Apply", "Appliquer"),
		("Cancel", "Annuler"),
		("Choose a directory", "Choisir un dossier"),
		("Choose a file", "Choisir un fichier"),
		("Clear", "Effacer"),
		("Close", "Fermer"),
		("Cu&t", "Co&uper"),
		("Elapsed time:", "Temps écoulé :"),
		("Elapsed time : ", "Temps écoulé : "),
		("Error", "Erreur"),
		("Estimated time:", "Temps estimé :"),
		("Estimated time : ", "Temps estimé : "),
		("Help", "Aide"),
		("Hide details", "Masquer les détails"),
		("Information", "Information"),
		("No", "Non"),
		("OK", "OK"),
		("Open", "Ouvrir"),
		("Open file", "Ouvrir un fichier"),
		("Please wait...", "Veuillez patienter..."),
		("Remaining time:", "Temps restant :"),
		("Remaining time : ", "Temps restant : "),
		("Save", "Enregistrer"),
		("Save file", "Enregistrer le fichier"),
		("Searching...", "Recherche..."),
		("Select &All", "Tout &sélectionner"),
		("Show details", "Afficher les détails"),
		("Warning", "Avertissement"),
		("Working...", "Traitement en cours..."),
		("Yes", "Oui"),
	];
	let wxstd_fr_mo = build_mo_bytes(wxstd_fr_entries, FRENCH_PLURALS);
	std::fs::write(out_dir.join("wxstd_fr.mo"), wxstd_fr_mo).expect("write wxstd_fr.mo");
}

// Plural rules for the embedded gettext catalogs.
const ONE_FORM: &str = "nplurals=1; plural=0;";
const SINGULAR_AND_PLURAL: &str = "nplurals=2; plural=(n != 1);";
const FRENCH_PLURALS: &str = "nplurals=2; plural=(n > 1);";

const ARABIC_PLURALS: &str = "nplurals=6; plural=(n == 0 ? 0 : n == 1 ? 1 : n == 2 ? 2 : n % 100 >= 3 && n % 100 <= 10 ? 3 : n % 100 >= 11 && n % 100 <= 99 ? 4 : 5);";

fn build_mo_bytes(entries: &[(&str, &str)], plural_forms: &str) -> Vec<u8> {
	let header = format!(
		"Content-Type: text/plain; charset=UTF-8\nContent-Transfer-Encoding: 8bit\nPlural-Forms: {plural_forms}\n"
	);
	let mut pairs: Vec<(&str, &str)> = Vec::with_capacity(entries.len() + 1);
	pairs.push(("", header.as_str()));
	pairs.extend_from_slice(entries);
	pairs.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
	pairs.dedup_by(|a, b| a.0 == b.0);

	let count = pairs.len() as u32;
	let orig_table_offset = 28u32;
	let trans_table_offset = orig_table_offset + count * 8;
	let mut data_offset = trans_table_offset + count * 8;

	let mut orig_descriptors = Vec::with_capacity((count * 8) as usize);
	let mut trans_descriptors = Vec::with_capacity((count * 8) as usize);
	let mut string_data = Vec::new();

	for (orig, _) in &pairs {
		let len = orig.len() as u32;
		orig_descriptors.extend_from_slice(&len.to_le_bytes());
		orig_descriptors.extend_from_slice(&data_offset.to_le_bytes());
		string_data.extend_from_slice(orig.as_bytes());
		string_data.push(0);
		data_offset += len + 1;
	}
	for (_, trans) in &pairs {
		let len = trans.len() as u32;
		trans_descriptors.extend_from_slice(&len.to_le_bytes());
		trans_descriptors.extend_from_slice(&data_offset.to_le_bytes());
		string_data.extend_from_slice(trans.as_bytes());
		string_data.push(0);
		data_offset += len + 1;
	}

	let mut mo = Vec::with_capacity(data_offset as usize);
	mo.extend_from_slice(&0x9504_12DEu32.to_le_bytes());
	mo.extend_from_slice(&0u32.to_le_bytes());
	mo.extend_from_slice(&count.to_le_bytes());
	mo.extend_from_slice(&orig_table_offset.to_le_bytes());
	mo.extend_from_slice(&trans_table_offset.to_le_bytes());
	mo.extend_from_slice(&0u32.to_le_bytes());
	mo.extend_from_slice(&0u32.to_le_bytes());
	mo.extend_from_slice(&orig_descriptors);
	mo.extend_from_slice(&trans_descriptors);
	mo.extend_from_slice(&string_data);
	mo
}

/// The catalog of the library strings (patois, ship-shape, wx-utils dialogs) for one language,
/// where `patois::embed_domain!()` reads it at compile time:
/// `locale/<lang>/LC_MESSAGES/whatsnap.mo`. Written only when it changed, so an unchanged
/// catalog doesn't touch the file.
fn write_patois_catalog(lang: &str, mo: &[u8]) {
	let dir = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap())
		.join("locale")
		.join(lang)
		.join("LC_MESSAGES");
	std::fs::create_dir_all(&dir).expect("create locale dir");
	let path = dir.join("whatsnap.mo");
	if std::fs::read(&path).ok().as_deref() != Some(mo) {
		std::fs::write(&path, mo).expect("write patois catalog");
	}
}

/// Lists every `po/<code>.po` so a new language needs no Rust change: the file
/// stem is the language code and its `X-Language-Name` header the menu label.
fn build_language_table() {
	let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string()));
	let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
	let mut entries: Vec<(String, String, PathBuf)> = Vec::new();
	if let Ok(dir) = std::fs::read_dir(root.join("po")) {
		for entry in dir.flatten() {
			let path = entry.path();
			if path.extension().and_then(|e| e.to_str()) != Some("po") {
				continue;
			}
			let Some(code) = path.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
			let text = std::fs::read_to_string(&path).unwrap_or_default();
			let name = text
				.lines()
				.find_map(|l| {
					l.trim()
						.strip_prefix("\"X-Language-Name:")
						.map(|r| r.trim().trim_end_matches("\\n\"").trim().to_string())
				})
				.unwrap_or_else(|| code.clone());
			entries.push((code, name, path));
		}
	}
	entries.sort();
	let mut out = String::from("pub(crate) static LANGUAGE_SOURCES: &[(&str, &str, &str)] = &[\n");
	for (code, name, path) in &entries {
		out.push_str(&format!("\t({code:?}, {name:?}, include_str!({:?})),\n", path.to_string_lossy()));
	}
	out.push_str("];\n");
	std::fs::write(out_dir.join("languages.rs"), out).expect("write languages.rs");
}
