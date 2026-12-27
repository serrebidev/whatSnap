#!/bin/bash
# Checks that whatSnap and its backend are still running 20 seconds after starting from a
# Linux package. The archive is extracted twice into one folder, as an update does.
#
# Usage: tools/linux/smoke-test.sh whatSnap.tar.gz|whatSnap.AppImage
set -euo pipefail

dir=$(mktemp -d)
case "$1" in
	*.AppImage)
		cp "$1" "$dir/whatSnap"
		chmod +x "$dir/whatSnap"
		;;
	*)
		tar -xzf "$1" -C "$dir"
		tar -xzf "$1" -C "$dir"
		# libasound and libstdc++ are deliberately not bundled (see bundle-deps.sh).
		test ! -e "$dir/lib/libasound.so.2"
		test ! -e "$dir/lib/libstdc++.so.6"
		if ldd "$dir/whatSnap.bin" | grep "not found"; then exit 1; fi
		;;
esac
xvfb-run -a dbus-run-session "$dir/whatSnap" &
sleep 20
pgrep -x whatSnap.bin
pgrep -x backend
pkill -x whatSnap.bin
