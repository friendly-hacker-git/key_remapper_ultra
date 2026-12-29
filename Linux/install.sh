#!/usr/bin/env bash
# Made with Open Code (AI) for the world
# Key Remapper Ultra installer.
#
# Installs the daemon binary, the GUI, the tray icon, the systemd user
# unit and - as the ONLY system changes this program ever makes - a
# udev rule for the input access and (best effort, requested) OpenRazer.
# At RUN TIME the program needs no root and only touches user folders.
#
# Options:
#   PREFIX=/usr install.sh        installation prefix (default /usr/local)
#   DESTDIR=... install.sh        staging for package builds (no system
#                                 changes, no OpenRazer installation)
#   --uninstall                   remove everything again
set -euo pipefail

PREFIX="${PREFIX:-/usr/local}"
DESTDIR="${DESTDIR:-}"
PROJECT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
UNINSTALL=false
[ "${1:-}" = "--uninstall" ] && UNINSTALL=true

say() { printf 'install: %s\n' "$*"; }
warn() { printf 'install: WARNING: %s\n' "$*" >&2; }

install_tree() {
    install -d -m 0755 "$DESTDIR$PREFIX/bin" "$DESTDIR$PREFIX/lib/key-remapper-ultra"
    install -m 0755 "$PROJECT/target/release/kru" "$DESTDIR$PREFIX/bin/kru"
    # GUI + profile module live together in the lib folder; the bin
    # symlink makes the GUI importable regardless of the prefix.
    install -m 0755 "$PROJECT/gui/kru-gui" "$DESTDIR$PREFIX/lib/key-remapper-ultra/kru-gui"
    install -m 0644 "$PROJECT/gui/kru_profile.py" "$DESTDIR$PREFIX/lib/key-remapper-ultra/kru_profile.py"
    install -m 0644 "$PROJECT/gui/sni_tray.py" "$DESTDIR$PREFIX/lib/key-remapper-ultra/sni_tray.py"
    ln -sfn "$PREFIX/lib/key-remapper-ultra/kru-gui" "$DESTDIR$PREFIX/bin/kru-gui"
    if [ ! -x "$DESTDIR$PREFIX/bin/kru" ]; then
        warn "target/release/kru is missing - build it first: cargo build --release"
    fi

    # Icon, desktop entry, docs.
    install -d -m 0755 "$DESTDIR$PREFIX/share/icons/hicolor/scalable/apps" \
                      "$DESTDIR$PREFIX/share/applications" \
                      "$DESTDIR$PREFIX/share/key-remapper-ultra/profiles" \
                      "$DESTDIR$PREFIX/share/doc/key-remapper-ultra"
    install -m 0644 "$PROJECT/gui/kru-icon.svg" \
        "$DESTDIR$PREFIX/share/icons/hicolor/scalable/apps/kru-icon.svg"
    install -m 0644 "$PROJECT/packaging/key-remapper-ultra.desktop" \
        "$DESTDIR$PREFIX/share/applications/key-remapper-ultra.desktop"
    install -m 0644 "$PROJECT/project_infos/README.md" \
        "$DESTDIR$PREFIX/share/doc/key-remapper-ultra/README.md"
    install -m 0644 "$PROJECT/project_infos/LICENSE" \
        "$DESTDIR$PREFIX/share/doc/key-remapper-ultra/LICENSE"

    # systemd user unit (login start; the GUI also starts the daemon
    # on its own when the unit is not enabled).
    install -d -m 0755 "$DESTDIR$PREFIX/lib/systemd/user"
    install -m 0644 "$PROJECT/systemd/key-remapper-ultra.service" \
        "$DESTDIR$PREFIX/lib/systemd/user/key-remapper-ultra.service"

    # OPTIONAL system unit (boot start with maximum priority).
    install -d -m 0755 "$DESTDIR$PREFIX/lib/systemd/system"
    install -m 0644 "$PROJECT/systemd/key-remapper-ultra-system.service" \
        "$DESTDIR$PREFIX/lib/systemd/system/key-remapper-ultra-system.service"

    # The udev rule that grants the input access without root. It is
    # also kept in /usr/share for the manual fallback.
    install -d -m 0755 "$DESTDIR$PREFIX/lib/udev/rules.d" \
                      "$DESTDIR$PREFIX/share/key-remapper-ultra"
    install -m 0644 "$PROJECT/packaging/70-key-remapper-ultra.rules" \
        "$DESTDIR$PREFIX/lib/udev/rules.d/70-key-remapper-ultra.rules"
    install -m 0644 "$PROJECT/packaging/70-key-remapper-ultra.rules" \
        "$DESTDIR$PREFIX/share/key-remapper-ultra/70-key-remapper-ultra.rules"
}

uninstall_tree() {
    rm -f "$DESTDIR$PREFIX/bin/kru" "$DESTDIR$PREFIX/bin/kru-gui"
    rm -rf "$DESTDIR$PREFIX/lib/key-remapper-ultra"
    rm -f "$DESTDIR$PREFIX/share/icons/hicolor/scalable/apps/kru-icon.svg"
    rm -f "$DESTDIR$PREFIX/share/applications/key-remapper-ultra.desktop"
    rm -f "$DESTDIR$PREFIX/lib/systemd/user/key-remapper-ultra.service"
    rm -f "$DESTDIR$PREFIX/lib/systemd/system/key-remapper-ultra-system.service"
    rm -f "$DESTDIR$PREFIX/lib/udev/rules.d/70-key-remapper-ultra.rules"
    rm -rf "$DESTDIR$PREFIX/share/key-remapper-ultra" \
           "$DESTDIR$PREFIX/share/doc/key-remapper-ultra"
    say "removed (user profiles stay in ~/.config/key-remapper-ultra)."
}

# Installs OpenRazer (best effort, exactly as documented by upstream):
# needed for Razer hardware DPI/LED control. Never fails the install.
ensure_openrazer() {
    say "installing OpenRazer (best effort - only for Razer hardware)"
    if command -v apt >/dev/null 2>&1; then
        if command -v add-apt-repository >/dev/null 2>&1; then
            add-apt-repository -y ppa:openrazer/stable || warn "cannot add the stable PPA"
            add-apt-repository -y ppa:openrazer/daily || warn "cannot add the daily PPA"
            apt-get update || warn "apt update failed"
            apt-get install -y openrazer-meta || warn "openrazer-meta could not be installed"
        else
            warn "software-properties-gtk is missing (add-apt-repository)"
        fi
    elif command -v dnf >/dev/null 2>&1; then
        dnf install -y kernel-devel || warn "kernel-devel failed"
        dnf config-manager addrepo --from-repofile=https://openrazer.github.io/hardware:razer.repo \
            || warn "cannot add the OpenRazer repository"
        dnf install -y openrazer-meta || warn "openrazer-meta could not be installed"
    elif command -v pacman >/dev/null 2>&1; then
        pacman -S --noconfirm openrazer-daemon || warn "openrazer-daemon could not be installed"
    elif command -v ujust >/dev/null 2>&1; then
        # Bazzite: ujust install-openrazer
        ujust install-openrazer || warn "ujust install-openrazer failed"
    else
        warn "unknown package manager - see the SteamOS guide in the README"
    fi
    # Add the calling user to the plugdev group (system independent
    # step from the OpenRazer instructions).
    if [ -n "${SUDO_USER:-}" ] && [ "${SUDO_USER}" != "root" ]; then
        usermod -a -G plugdev "$SUDO_USER" || warn "cannot add $SUDO_USER to plugdev"
    fi
}

apply_system_changes() {
    [ -n "$DESTDIR" ] && return 0   # staging only - never touch the system
    # Activate the udev rule.
    if command -v udevadm >/dev/null 2>&1; then
        udevadm control --reload-rules || true
        udevadm trigger || true
    fi
    say "input access rule installed (takes effect after the next login)."
    if [ "${KRU_SKIP_OPENRAZER:-0}" != "1" ]; then
        ensure_openrazer
    fi
    say "done. Start from the application menu or: systemctl --user enable --now key-remapper-ultra"
}

if $UNINSTALL; then
    uninstall_tree
    exit 0
fi

install_tree
apply_system_changes
