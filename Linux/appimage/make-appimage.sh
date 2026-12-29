#!/usr/bin/env bash
# Made with Open Code (AI) for the world
# Builds the Key Remapper Ultra AppImage (works on Bazzite, SteamOS and
# every normal distribution - needs NO root and no system changes).
#
# Requirements on the build machine: the Rust binary (cargo build
# --release) and appimagetool (APPIMAGETOOL=..., from PATH, or
# downloaded into ~/.cache/kru-appimagetool automatically). On systems
# without FUSE point APPIMAGETOOL at a wrapper that adds
# --appimage-extract-and-run.
# The TARGET system needs python3, python3-gi and GTK 3 for the GUI
# (the tray and the daemon itself run without them).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT="$(cd "$HERE/.." && pwd)"
VERSION="$(grep -m1 '^version' "$PROJECT/Cargo.toml" | sed 's/.*"\(.*\)"/\1/')"
WORK="$(mktemp -d /tmp/kru-appimage.XXXXXX)"
trap 'rm -rf "$WORK"' EXIT

command -v cargo >/dev/null 2>&1 || { echo "cargo build --release first (PATH)"; exit 1; }
[ -x "$PROJECT/target/release/kru" ] || { echo "target/release/kru missing"; exit 1; }

ROOT="$WORK/Key.Remapper.Ultra.AppDir"
install -d -m 0755 "$ROOT/usr/bin" "$ROOT/usr/share/applications" \
    "$ROOT/usr/share/icons/hicolor/scalable/apps"
install -m 0755 "$PROJECT/target/release/kru" "$ROOT/usr/bin/kru"
install -m 0755 "$PROJECT/gui/kru-gui" "$ROOT/usr/bin/kru-gui"
cp -a "$PROJECT/gui/kru_profile.py" "$ROOT/usr/bin/kru_profile.py"
cp -a "$PROJECT/gui/sni_tray.py" "$ROOT/usr/bin/sni_tray.py"
cp -a "$PROJECT/gui/kru-icon.svg" "$ROOT/usr/bin/kru-icon.svg"
cp -a "$PROJECT/gui/kru-icon.svg" "$ROOT/usr/share/icons/hicolor/scalable/apps/kru-icon.svg"
sed 's|/usr/bin/kru-gui|kru-gui|' "$PROJECT/packaging/key-remapper-ultra.desktop" \
    > "$ROOT/usr/share/applications/key-remapper-ultra.desktop"

cat > "$ROOT/AppRun" <<'RUNEOF'
#!/bin/sh
# Made with Open Code (AI) for the world
HERE="$(dirname "$(readlink -f "$0")")"
export PATH="$HERE/usr/bin:$PATH"
export XDG_DATA_DIRS="$HERE/usr/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
exec "$HERE/usr/bin/kru-gui" "$@"
RUNEOF
chmod 0755 "$ROOT/AppRun"
cp "$PROJECT/gui/kru-icon.svg" "$ROOT/.DirIcon"
cp "$PROJECT/gui/kru-icon.svg" "$ROOT/kru-icon.svg"
# appimagetool looks for the desktop file at the AppDir ROOT (older
# releases do not look into usr/share/applications).
cp "$ROOT/usr/share/applications/key-remapper-ultra.desktop" "$ROOT/key-remapper-ultra.desktop"

TOOL="${APPIMAGETOOL:-$(command -v appimagetool || true)}"
if [ -z "$TOOL" ]; then
    CACHE="$HOME/.cache/kru-appimagetool"
    install -d "$CACHE"
    if [ ! -x "$CACHE/appimagetool" ]; then
        echo "downloading appimagetool once into $CACHE ..."
        curl -sSL -o "$CACHE/appimagetool" \
            "https://github.com/AppImage/appimagetool/releases/latest/download/appimagetool-x86_64.AppImage"
        chmod +x "$CACHE/appimagetool"
    fi
    TOOL="$CACHE/appimagetool"
fi

ARCH="$(uname -m)"
mkdir -p "$PROJECT/packages"
"$TOOL" "$ROOT" "$PROJECT/packages/Key Remapper Ultra $ARCH.AppImage"
echo "AppImage built: packages/Key Remapper Ultra $ARCH.AppImage"
