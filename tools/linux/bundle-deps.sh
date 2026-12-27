#!/bin/bash
# Bundle whatSnap, its Go backend and the shared libraries a minimal
# Debian or Fedora install may not ship, into one directory.
#
# Usage: tools/linux/bundle-deps.sh [binary] [output-dir]
set -euo pipefail

BIN=${1:-target/release/whatSnap}
OUT=${2:-dist/whatSnap-linux-$(uname -m)}
BACKEND="$(dirname "$BIN")/backend/backend"

rm -rf "$OUT/lib"
mkdir -p "$OUT/lib" "$OUT/backend"
cp "$BIN" "$OUT/whatSnap.bin"
cp "$BACKEND" "$OUT/backend/backend"

# Every library ldd resolves, minus the core C runtime pieces that are
# part of every base install, and minus libasound: ALSA's library has a
# distro-specific plugin directory compiled in (Debian:
# /usr/lib/x86_64-linux-gnu/alsa-lib, Fedora: /usr/lib64/alsa-lib), so a
# bundled copy cannot load the pulse/pipewire plugin that the "default"
# device routes through on another distro and every capture/playback
# open fails with ENXIO. libasound's ABI is stable and every desktop
# install ships it, so use the system copy, whose plugins always match.
# libstdc++ stays out because system libraries loaded later can need a newer
# one than the build machine's.
ldd "$BIN" | awk '/=> \//{print $3} /^\//{print $1}' | while read -r lib; do
	case "$(basename "$lib")" in
		libc.so.* | libm.so.* | libdl.so.* | libpthread.so.* | librt.so.* | ld-linux*.so.* | libgcc_s.so.* | libstdc++.so.* | libasound.so.*) ;;
		*) cp -L "$lib" "$OUT/lib/" ;;
	esac
done

# In the program rather than LD_LIBRARY_PATH, so that autostart and restarts,
# which start whatSnap.bin itself, find the libraries too, and the programs
# whatSnap opens (browser, ffmpeg, DNF) keep the system's. DT_RPATH, not
# DT_RUNPATH, because it also covers what the bundled libraries load.
patchelf --force-rpath --set-rpath '$ORIGIN/lib' "$OUT/whatSnap.bin"

cat > "$OUT/whatSnap" <<'EOF'
#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
# An AppImage sets these for its own start; the programs whatSnap opens shouldn't see them.
unset ARGV0 OWD
exec "$here/whatSnap.bin" "$@"
EOF
chmod +x "$OUT/whatSnap" "$OUT/whatSnap.bin" "$OUT/backend/backend"
echo "bundled into $OUT"
