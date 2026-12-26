# whatSnap

<img src="assets/logo.png" alt="whatSnap logo: a duck in a chat bubble on a green circle" width="128">

whatSnap is a lightweight, fast, and accessible WhatsApp client for Windows, with a Linux port in preview. It is designed to be completely usable with screen readers and the keyboard. It does not use a browser or WhatsApp Web in the background. It links to your phone as a WhatsApp companion device, the same way WhatsApp Web and WhatsApp for Windows do.

whatSnap is in development. Each change to `master` builds a new Development Build on the Releases page, and whatSnap updates itself to it.

## Disclaimer

whatSnap is an unofficial client. It is not made, supported, or endorsed by WhatsApp or Meta, and it is not affiliated with them in any way. WhatsApp is a trademark of its owner, and whatSnap uses the name only to say what service it connects to.

Using a third-party client may go against the WhatsApp Terms of Service. There is no promise that whatSnap will keep working, or that WhatsApp won't limit, suspend, or ban an account that uses it. This can happen at any time, without warning, and it is not something the whatSnap developers can undo.

You use whatSnap at your own risk. If you can't afford to lose your WhatsApp account, or the messages and media in it, don't use whatSnap with that account. The software comes as is, with no warranty of any kind. The authors and contributors of whatSnap are not responsible for anything that happens to your account, your data, or your device because you used it, including restrictions, bans, and lost messages. By using whatSnap, you accept these risks.

## Documentation

For a comprehensive user guide, including a full list of features and hotkeys, please see the [User Manual](doc/readme.md).

## How whatSnap Is Built

whatSnap has two programs:

- `whatSnap.exe` is the user interface. It is written in Rust with [wxDragon](https://github.com/AllenDang/wxDragon), so all controls are native Windows controls. The message list is a custom control that uses [AccessKit](https://accesskit.dev).
- `backend.exe` connects to WhatsApp. It is written in Go, with a fork of [whatsmeow](https://github.com/aryanchoudharypro/whatsmeow) for the protocol and a fork of meowcaller for calls. It keeps the session and the message history in a SQLite database.

`whatSnap.exe` starts `backend.exe` and talks to it over a named pipe, one JSON message per line. The backend runs a WhatsApp client for every linked account, each with its own database folder, and every message on the pipe names its account. The window shows one account; the others stay connected so their messages and calls still alert. During a call, the microphone and speaker audio goes between the two programs over a local UDP socket instead. A third, small program, `whatSnapShare.exe` in `share-target/`, adds whatSnap to the Windows Share menu.

Some internal names still say `whantv`, the app's old name: the pipe names, the single instance mutex, registry values, and the Go module name. They stay that way so that an old and a new build can't run at the same time, and no registry data has to move.

## Building

On Windows, you'll need:

- Rust `1.88.0` or later, with the MSVC toolchain.
- Go, at the version in `backend/go.mod`.
- CMake and Ninja, for building wxDragon. In addition, you also need LLVM, from LLVM.org.
- The Windows SDK, for `makeappx`. The Visual Studio C++ tools install it.

```batch
cargo build --release
```

`build.rs` also runs `go build` in `backend/`, so this one command makes both programs. It generates `target/release/whatSnap.exe` and `target/release/backend/backend.exe`. Keep the two together: `whatSnap.exe` looks for the backend in the `backend` folder next to it. The build also converts `doc/readme.md` to `readme.html`, and fills in the installer script `packaging/whatSnap.iss.in` as `whatSnap.iss`, both in `target/release`.

### Linux

The Linux port uses GTK 3. Video calls, sharing the screen or the computer's sound, video playback, spell check, Windows Hello, and replying from a notification aren't available there yet. To build, you'll need Rust, Go, CMake, Ninja, Clang, ffmpeg, gettext, and the development packages of GTK 3, OpenSSL, and ALSA. `.github/workflows/linux.yml` has the exact list for Debian 13.

`cargo build --release` makes `target/release/whatSnap` and `target/release/backend/backend`. `tools/linux/bundle-deps.sh`, which needs `patchelf`, puts them in one folder with the libraries they need, and that folder runs on Debian 13 and Fedora 45.

### Release Packages

`cargo release` builds everything that a release needs:

- `target\release\whatSnap_setup.exe`, the installer.
- `target\release\whatSnap.zip`, the portable version.
- On Linux, only `target/release/whatSnap.tar.gz` and `target/release/whatSnap.rpm`.

`cargo release` builds for the architecture of the machine it runs on. On an arm64 machine the files are named `whatSnap_setup-arm64.exe` and `whatSnap-arm64.zip`, and the update check in an arm64 build looks for those names.

It reads the version from `Cargo.toml`. You don't need to install Inno Setup: if it isn't installed, `cargo release` downloads it one time to a cache for your user. The code is in `xtask/`, and it uses [shipfitter](https://crates.io/crates/shipfitter).

### Update Signatures

whatSnap updates itself with [ship-shape](https://crates.io/crates/ship-shape). It installs an update only when the update's minisign signature verifies with the public key in `src/platform/update_check.rs`. On Linux it extracts the new `whatSnap.tar.gz` over its own folder. A copy installed from an RPM instead downloads the new `whatSnap.rpm`, and has DNF install it after the system asks for the password. In any other folder it can't write to, it doesn't update itself. When the `MINISIGN_KEY` and `MINISIGN_PASSWORD` environment variables are set, `cargo release` signs the packages, and writes a `.minisig` file beside each one. Without the key, it makes the files but doesn't sign them. To sign other files, use `cargo run -p xtask -- sign <file>`.

### Releases

GitHub Actions builds each push to `master` and each pull request into it. There are two kinds of release:

- Development Build: each push to `master`, or a manually dispatched build on `master` (including daily WhatsApp version updates), replaces the `latest` release, for Windows and for Linux on x64. Its notes list the 50 most recent commits, newest first, as `- <7-character hash> <subject>`, always including the built commit even when it has a version tag. The update check reads these lines; since 0.2.0 it only follows the Development Build.
- Stable releases: to publish one, set the version in `Cargo.toml` and commit. Then push a tag with the same version, for example `v0.1.0`, or make it on GitHub with "Draft a new release", choosing a new tag on `master`. The release workflow checks that the tag and `Cargo.toml` agree, builds and signs the files, and attaches them to the release. Write the changelog on the release page. Since 0.2.0 the app no longer offers a stable channel, so a version tag only matters to copies older than 0.2.0 that still follow it.

Both workflows need the `MINISIGN_KEY` and `MINISIGN_PASSWORD` secrets.

## Before Committing

Run the formatter before you commit changes:

```batch
cargo +nightly fmt
```

Set up the repository pre-commit hooks from the repo root:

```batch
cargo install prek
prek install
```

These are the checks CI runs:

```batch
cargo +nightly fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
cd backend
go vet ./...
go test ./...
```

The backend tests run on Windows and Linux. On Linux, you can also check the Windows backend with `GOOS=windows go vet ./...`.

## Testing on a Real Phone

Some features, such as calls and settings that sync with your phone, can only be checked with a real WhatsApp account. The User Manual lists the ones that haven't been tested that way yet.

## License

whatSnap is two programs with different licenses:

- `whatSnap.exe` and `whatSnapShare.exe` are licensed under the [MIT License](LICENSE).
- `backend.exe` is licensed under the [GNU General Public License version 3](backend/LICENSE), because it links libsignal, which is GPLv3.

For the licenses of the libraries that whatSnap uses, see [Third-Party Notices](THIRD-PARTY-NOTICES.md).
