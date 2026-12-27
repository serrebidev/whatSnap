#!/bin/bash
# Packs the folder that bundle-deps.sh made as an AppImage: the AppImage project's runtime
# followed by a squashfs image of the files.
#
# Usage: tools/linux/build-appimage.sh bundle-dir output.AppImage
set -euo pipefail

RUNTIME_URL=https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
RUNTIME_SHA256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

root=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

curl -fsSL --retry 3 -o "$work/runtime" "$RUNTIME_URL"
echo "$RUNTIME_SHA256  $work/runtime" | sha256sum -c --quiet

cp -a "$1" "$work/app"
ln -s whatSnap "$work/app/AppRun"
cp "$root/assets/logo.png" "$work/app/whatsnap.png"
ln -s whatsnap.png "$work/app/.DirIcon"
cat > "$work/app/whatsnap.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=whatSnap
Comment=Accessible WhatsApp client
Exec=whatSnap
Icon=whatsnap
Categories=Network;InstantMessaging;
Terminal=false
EOF
mksquashfs "$work/app" "$work/image" -root-owned -noappend -comp zstd -quiet -no-progress
cat "$work/runtime" "$work/image" > "$2"
chmod +x "$2"
