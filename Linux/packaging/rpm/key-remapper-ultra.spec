# Made with Open Code (AI) for the world
Name:           key-remapper-ultra
Version:        @VERSION@
Release:        @RELEASE@%{?dist}
Summary:        Profile based input remapping for every device (Rust core)
License:        CC0-1.0
URL:            https://opencode.ai
Source0:        root.tar.gz

Requires:       /usr/bin/python3
Requires:       python3-gobject
Requires:       gtk3
Recommends:     libayatana-appindicator-glib
Recommends:     libnotify
Recommends:     xdg-utils

%description
Key Remapper Ultra remaps the keys and buttons of keyboards, mice,
gamepads and keypads through per device profiles: hold triggers, key
combinations, text macros, program starts, DPI steps and per
application profiles. The remapping core is a dependency free Rust
daemon that never needs root at run time; a GTK window with a system
tray icon steers it.

%prep
rm -rf %{_builddir}/payload
mkdir -p %{_builddir}/payload
tar -xzf %{SOURCE0} -C %{_builddir}/payload

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}
cp -a %{_builddir}/payload/. %{buildroot}/

%files
%attr(0755,root,root) %{_bindir}/kru
%attr(0755,root,root) %{_bindir}/kru-gui
%{_prefix}/lib/key-remapper-ultra/*
%{_prefix}/lib/systemd/user/key-remapper-ultra.service
%{_prefix}/lib/systemd/system/key-remapper-ultra-system.service
%{_prefix}/lib/udev/rules.d/70-key-remapper-ultra.rules
%{_datadir}/key-remapper-ultra/*
%{_datadir}/icons/hicolor/scalable/apps/kru-icon.svg
%{_datadir}/applications/key-remapper-ultra.desktop
%{_datadir}/doc/key-remapper-ultra/*

%post
if command -v udevadm >/dev/null 2>&1; then
    udevadm control --reload-rules || true
    udevadm trigger || true
fi
echo "key-remapper-ultra: log out and back in once so the input access"
echo "key-remapper-ultra: applies, then start it from the application menu."
exit 0
