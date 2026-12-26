#!/bin/bash
# Packs the folder that bundle-deps.sh made as an RPM that installs it in /opt/whatsnap.
#
# Usage: tools/linux/build-rpm.sh bundle-dir output.rpm
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
bundle=$(realpath "$1")
out=$(realpath -m "$2")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

version=$(grep -m1 '^version' "$root/Cargo.toml" | cut -d'"' -f2)
# DNF only installs a build that sorts after the installed one, so the release starts with the
# commit's time.
release=$(TZ=UTC git -C "$root" log -1 --date=format-local:%Y%m%d%H%M%S --format=%cd.g%h --abbrev=7)
glibc=$(objdump -T "$bundle/whatSnap.bin" "$bundle"/lib/*.so* | grep -o 'GLIBC_2\.[0-9]*' | sort -uV | tail -1)

rpmbuild -bb --quiet \
	--define "_topdir $work" \
	--define "app_version $version" \
	--define "app_release $release" \
	--define "app_bundle $bundle" \
	--define "app_icon $root/assets/logo.png" \
	--define "app_glibc $glibc" \
	"$root/packaging/whatsnap.spec"
mv "$work"/RPMS/*/*.rpm "$out"
