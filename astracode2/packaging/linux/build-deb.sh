#!/bin/sh
set -eu
VERSION=${1:-0.1.0}
CLI=${2:-target/bin/astracode}
TUI=${3:-target/bin/astracode-tui}
DESKTOP=${4:-target/bin/astracode-desktop}
OUT=${5:-target/astracode_${VERSION}_amd64.deb}
ROOT=$(mktemp -d)
trap 'rm -rf "$ROOT"' EXIT
mkdir -p "$ROOT/pkg/DEBIAN" "$ROOT/pkg/usr/bin" "$ROOT/pkg/opt/astracode/lib" "$ROOT/pkg/usr/share/applications"
cp "$CLI" "$ROOT/pkg/usr/bin/astracode"
cp "$TUI" "$ROOT/pkg/usr/bin/astracode-tui"
cp "$DESKTOP" "$ROOT/pkg/opt/astracode/astracode-desktop-bin"
if [ -f /usr/local/lib/libwgpu_native.so ]; then
  cp /usr/local/lib/libwgpu_native.so "$ROOT/pkg/opt/astracode/lib/libwgpu_native.so"
fi
cat > "$ROOT/pkg/usr/bin/astracode-desktop" <<'LAUNCHER'
#!/bin/sh
export LD_LIBRARY_PATH="/opt/astracode/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec /opt/astracode/astracode-desktop-bin "$@"
LAUNCHER
chmod 755 "$ROOT/pkg/usr/bin/astracode" "$ROOT/pkg/usr/bin/astracode-tui" "$ROOT/pkg/usr/bin/astracode-desktop" "$ROOT/pkg/opt/astracode/astracode-desktop-bin"
cat > "$ROOT/pkg/usr/share/applications/astracode.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Astracode
Comment=Native AI coding agent
Exec=astracode-desktop
Terminal=false
Categories=Development;IDE;
DESKTOP
cat > "$ROOT/pkg/DEBIAN/control" <<CONTROL
Package: astracode
Version: $VERSION
Section: devel
Priority: optional
Architecture: amd64
Maintainer: Astracode contributors
Description: Native AI coding agent written in Blood
 Includes the Astracode CLI, TUI, native desktop application, and bundled
 wgpu-native runtime used by the Linux desktop renderer.
CONTROL
dpkg-deb --build "$ROOT/pkg" "$OUT"
echo "$OUT"
