#!/bin/bash
# Extracts the Linux package twice into one folder, as an update does, and checks
# that whatSnap and its backend are still running 20 seconds after starting.
#
# Usage: tools/linux/smoke-test.sh whatSnap.tar.gz
set -euo pipefail

dir=$(mktemp -d)
tar -xzf "$1" -C "$dir"
tar -xzf "$1" -C "$dir"
# libasound is deliberately not bundled (see bundle-deps.sh).
test ! -e "$dir/lib/libasound.so.2"
if ldd "$dir/whatSnap.bin" | grep "not found"; then exit 1; fi
xvfb-run -a dbus-run-session "$dir/whatSnap" &
sleep 20
pgrep -x whatSnap.bin
pgrep -x backend
pkill -x whatSnap.bin
