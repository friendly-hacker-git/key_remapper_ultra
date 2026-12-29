#!/usr/bin/env bash
# Made with Open Code (AI) for the world
# Builds the four Linux packages of Key Remapper Ultra:
# Debian .deb, Ubuntu .deb, Fedora .rpm and Arch .pkg.tar.zst.
# The Rust binary is architecture specific: this host builds amd64;
# arm64/armhf need a build on the matching machine (same commands).
set -euo pipefail
umask 022

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT="$(cd "$HERE/.." && pwd)"
PKG="key-remapper-ultra"
VERSION="$(grep -m1 '^version' "$PROJECT/Cargo.toml" | sed 's/.*"\(.*\)"/\1/')"
RELEASE="1"
ARCH="$(uname -m)"
FINAL_OUT="$PROJECT/packages"
WORK="$(mktemp -d /tmp/kru-package.XXXXXX)"
OUT="$WORK/out"
STAGE="$WORK/root"
BSDTAR="${BSDTAR:-}"
RPMBUILD="${RPMBUILD:-}"

cleanup() { rm -rf "$WORK"; }
trap cleanup EXIT

die() { printf 'build: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "missing build tool: $1"; }

need dpkg-deb
need gzip
need python3
need sha256sum
need tar
[ -n "${BSDTAR:-}" ] && [ -x "${BSDTAR:-}" ] || die "missing build tool: bsdtar (set BSDTAR=/path/to/bsdtar)"
[ -n "${RPMBUILD:-}" ] && [ -x "${RPMBUILD:-}" ] || die "missing build tool: rpmbuild (set RPMBUILD=/path/to/rpmbuild)"

install -d -m 0755 "$OUT" "$STAGE"

# ---------------- stage (the install.sh does the whole tree) --------
DESTDIR="$STAGE" PREFIX=/usr "$PROJECT/install.sh" >/dev/null
[ -x "$STAGE/usr/bin/kru" ] || die "the Rust binary is missing - run: cargo build --release"
install -d -m 0755 "$STAGE/usr/share/doc/$PKG"
install -m 0644 "$HERE/packages-README.md" "$STAGE/usr/share/doc/$PKG/packages-README.md"
cat > "$STAGE/usr/share/doc/$PKG/copyright" <<'EOF'
Key Remapper Ultra
==================

Author: Open Code (AI) with @FriendlyHacker

License: CC0 1.0 Universal (no copyright, freely usable)
EOF

# ---------------- Debian / Ubuntu -----------------------------------
build_deb() {
    local distro="$1"
    local root="$WORK/deb-$distro"
    rm -rf "$root"
    cp -a "$STAGE" "$root"
    install -d -m 0755 "$root/DEBIAN"
    local size
    size="$(du -sk "$root" | awk '{print $1}')"
    cat > "$root/DEBIAN/control" <<EOF
Package: $PKG
Version: $VERSION-$RELEASE
Section: utils
Priority: optional
Architecture: $(dpkg --print-architecture)
Maintainer: Open Code (AI) <noreply@localhost>
Installed-Size: $size
Depends: python3, python3-gi, gir1.2-gtk-3.0
Recommends: gir1.2-ayatanaappindicator3-0.1, libnotify-bin, xdg-utils
Conflicts: key-remapper-ultra
Replaces: key-remapper-ultra
Homepage: https://opencode.ai
X-Package-Distro: $distro
Description: Profile based input remapping for every device (Rust core)
 Key Remapper Ultra remaps the keys and buttons of keyboards, mice,
 gamepads and keypads through per device profiles: hold triggers, key
 combinations, text macros, program starts, DPI steps and per
 application profiles. The remapping core is a dependency free Rust
 daemon that never needs root at run time; a GTK window with a system
 tray icon steers it.
EOF
    cat > "$root/DEBIAN/postinst" <<'EOF'
#!/bin/sh
# Made with Open Code (AI) for the world
set -e
if command -v udevadm >/dev/null 2>&1; then
    udevadm control --reload-rules || true
    udevadm trigger || true
fi
echo "key-remapper-ultra: log out and back in once so the input access"
echo "key-remapper-ultra: applies, then start it from the application menu."
exit 0
EOF
    chmod 0555 "$root/DEBIAN/postinst"
    dpkg-deb --build --root-owner-group "$root" "$OUT/Key_Remapper_Ultra_$distro.deb" >/dev/null
}

# ---------------- Debian / Ubuntu for ARM64 -------------------------
# The Rust binary is architecture specific: when the aarch64 cross
# build exists (see the project README), ARM64 debs for Debian,
# Ubuntu and Raspberry Pi OS are built with the same tree.
build_deb_arm() {
    local distro="$1"
    local arm_bin="$PROJECT/target/aarch64-unknown-linux-gnu/release/kru"
    [ -x "$arm_bin" ] || return 0
    local root="$WORK/deb-arm-$distro"
    rm -rf "$root"
    cp -a "$STAGE" "$root"
    install -m 0755 "$arm_bin" "$root/usr/bin/kru"
    install -d -m 0755 "$root/DEBIAN"
    local size
    size="$(du -sk "$root" | awk '{print $1}')"
    cat > "$root/DEBIAN/control" <<EOF
Package: $PKG
Version: $VERSION-$RELEASE
Section: utils
Priority: optional
Architecture: arm64
Maintainer: Open Code (AI) <noreply@localhost>
Installed-Size: $size
Depends: python3, python3-gi, gir1.2-gtk-3.0
Recommends: gir1.2-ayatanaappindicator3-0.1, libnotify-bin, xdg-utils
Conflicts: key-remapper-ultra
Replaces: key-remapper-ultra
Homepage: https://opencode.ai
X-Package-Distro: $distro-arm64
Description: Profile based input remapping for every device (Rust core)
 Key Remapper Ultra remaps the keys and buttons of keyboards, mice,
 gamepads and keypads through per device profiles. ARM64 build for
 Raspberry Pi OS / Ubuntu / Debian on arm64 hardware.
EOF
    cat > "$root/DEBIAN/postinst" <<'POSTEOF'
#!/bin/sh
# Made with Open Code (AI) for the world
set -e
if command -v udevadm >/dev/null 2>&1; then
    udevadm control --reload-rules || true
    udevadm trigger || true
fi
echo "key-remapper-ultra: log out and back in once so the input access"
echo "key-remapper-ultra: applies, then start it from the application menu."
exit 0
POSTEOF
    chmod 0555 "$root/DEBIAN/postinst"
    dpkg-deb --build --root-owner-group "$root" "$OUT/Key_Remapper_Ultra_$distro_ARM64.deb" >/dev/null
}

# ---------------- Arch Linux ----------------------------------------
build_arch() {
    local arch_dir="$WORK/arch"
    rm -rf "$arch_dir"
    cp -a "$STAGE" "$arch_dir"
    local size builddate
    size="$(find "$arch_dir" -type f -printf '%s\n' | awk '{s+=$1} END {print s+0}')"
    builddate="$(date +%s)"
    cat > "$arch_dir/.PKGINFO" <<EOF
# Generated by build.sh
pkgname = $PKG
pkgbase = $PKG
xdata = pkgtype=pkg
pkgver = $VERSION-$RELEASE
pkgdesc = Profile based input remapping for every device (Rust core)
url = https://opencode.ai
builddate = $builddate
packager = Open Code (AI) <noreply@localhost>
size = $size
arch = $ARCH
license = CC0-1.0
depend = python
depend = python-gobject
depend = gtk3
optdepend = libayatana-appindicator: system tray icon
optdepend = libnotify: desktop notifications
optdepend = xdg-utils: open files with the default application
EOF
    cat > "$arch_dir/.BUILDINFO" <<EOF
format = 2
pkgname = $PKG
pkgbase = $PKG
pkgver = $VERSION-$RELEASE
pkgarch = $ARCH
packager = Open Code (AI) <noreply@localhost>
builddate = $builddate
builddir = /build
startdir = /startdir
buildtool = manual
buildtoolver = 1
buildenv = !distcc
buildenv = color
options = !strip
options = !debug
EOF
    chmod 0644 "$arch_dir/.PKGINFO" "$arch_dir/.BUILDINFO"

    "$BSDTAR" -cf - --format=mtree \
        --uid 0 --gid 0 --uname root --gname root \
        --options='!all,use-set,type,uid,gid,mode,time,size,sha256,link' \
        -C "$arch_dir" . | grep -v '^\. ' | gzip -n > "$WORK/arch.MTREE"
    install -m 0644 "$WORK/arch.MTREE" "$arch_dir/.MTREE"

    "$BSDTAR" --uid 0 --gid 0 --uname root --gname root --format=pax --zstd \
        -cf "$OUT/Key_Remapper_Ultra_Arch.pkg.tar.zst" -C "$arch_dir" .
}

# ---------------- Fedora --------------------------------------------
build_rpm() {
    local rpmdir="$WORK/rpm"
    rm -rf "$rpmdir"
    for name in BUILD BUILDROOT RPMS SOURCES SPECS SRPMS; do
        install -d -m 0755 "$rpmdir/$name"
    done
    tar -czf "$rpmdir/SOURCES/root.tar.gz" -C "$STAGE" .
    sed -e "s/@VERSION@/$VERSION/" -e "s/@RELEASE@/$RELEASE/" -e "s/@ARCH@/$ARCH/" \
        "$HERE/rpm/key-remapper-ultra.spec" > "$rpmdir/SPECS/$PKG.spec"
    "$RPMBUILD" -bb --define "_topdir $rpmdir" \
        --buildroot "$rpmdir/BUILDROOT" "$rpmdir/SPECS/$PKG.spec" >/dev/null 2>&1
    mv "$rpmdir/RPMS/$ARCH/"*.rpm "$OUT/Key_Remapper_Ultra_Fedora.rpm"
}

write_docs() {
    install -m 0644 "$HERE/packages-README.md" "$OUT/README.md"
    install -m 0644 "$PROJECT/project_infos/LICENSE" "$OUT/LICENSE"
    (
        cd "$OUT"
        printf '# Made with Open Code (AI) for the world\n' > SHA256SUMS
        find . -maxdepth 1 -type f \
            \( -name '*.deb' -o -name '*.rpm' -o -name '*.pkg.tar.zst' -o -name '*.AppImage' -o -name '*.flatpak' \) \
            -printf '%f\n' | sort | while IFS= read -r name; do \
                sha256sum "$name" >> SHA256SUMS; \
            done
        # The AppImage is built by appimage/make-appimage.sh directly into
        # the packages folder - take it into the sums when it is there.
        find "$FINAL_OUT" -maxdepth 1 -type f \
            \( -name '*.AppImage' -o -name '*.flatpak' \) \
            -printf '%f\n' | sort | while IFS= read -r name; do \
                [ -f "$name" ] || (cd "$FINAL_OUT" && sha256sum "$name") >> SHA256SUMS; \
            done
    )
}

build_deb Debian
build_deb Ubuntu
build_deb_arm Debian
build_deb_arm Ubuntu
build_arch
build_rpm
write_docs
mkdir -p "$FINAL_OUT"
cp -a "$OUT/." "$FINAL_OUT/"
printf 'Built %s-%s-%s packages in %s\n' "$PKG" "$VERSION" "$RELEASE" "$FINAL_OUT"
