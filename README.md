# Key Remapper Ultra

Made with Open Code (AI) for the world
One remapper for keyboards, mice and game pads - **Linux**, **Windows**
and **macOS** share the profile format and the remapping core. The
Rust core (profiles, hold triggers, combinations, anti-lock, DPI
steps up to 7000, per-app rules) is built and unit tested on all
three ports; real hardware tests happen on the target machines.

## Status overview
| Subproject | Status | Version |
| --- | --- | --- |
| Linux | Early Alpha | 0.1.0 |
| Windows | Early Alpha | 0.1.0 |
| macOS | Early Alpha | 0.1.0 |

---

<!-- merged subproject readme: Linux -->

# Key Remapper Ultra

Made with Open Code (AI) for the world

> **Status: Early Alpha, Testing needed, Bug reports welcome, Commits appreciated**
> The remapping core (profiles, hold triggers, combinations, anti-lock, DPI steps, per-app rules) is built and unit tested, the daemon and the GUI run; real hardware tests (grab, inject, tray) happen on target machines now.


*This Program has* **NO COPYRIGHT** *protection and is* **FREE TO USE** *for*
*everyone!*
*Feel free to use it however you want!*

*But think of: Supporting* **this original** *and committing code to it for*
*making it better will make* **EVERYBODY** *profit.*
*To copy and improve this program just for yourself is fine too but egoistic.*



**The aim of this program:** Making the best key remapper ever seen since razer synapse but lightweight, without the need of online services, free and open yource without any copyright for everyone on every system!
You do want to help with development? Feel free to help whenever and however you want to!



This program is made for all those who want to get rid of annoying bloat software like razer synapse and for those who might need a software capable of devices of different manufacturers all at once.
This Program also is for those who want to make even normal hardware feel like high end gaming hardware with all its features.
It is also made for those missing keyboard shortcuts of linux under windows or macOS or shortcuts from windows on linux and so on.


For RGB hardware I highly recommend OpenRGB ( https://openrgb.org/ ) as an alternative to e.g. razer chroma. For things like a music visualizer or other andvanced features you might want to check out OpenRGB SDK ( https://openrgb.org/sdk.html ).



## What it does

Key Remapper Ultra remaps the keys and buttons of **every input**
**device** - keyboards, mice, gamepads, keypads - through profiles:

- **Multiple profiles per device**, stored as plain `.txt` files (in
  `~/.config/key-remapper-ultra/profiles`), exportable/importable to
  and from any folder. A profile is named after its device by default
  and matches by vendor:product - a second identical device or another
  USB port still matches (profiles are per product, not per socket).
- **Every key of a device can be read automatically**: the "New
  profile from device" function writes a template with every key and
  its standard assignment. When the key list cannot be read, the
  program clearly reports that this step failed.
- **Triggers per key**: press, hold for N seconds, key combination,
  combination held for N seconds.
- **Actions per trigger**: a letter/digit/symbol, scroll up/down/left/
  right, wheel click, joystick directions, a key combination, a fixed
  text, switching to another profile, cycling the pointer speed
  ("DPI"), opening a program/file/script, running a command, custom
  key input, and toggling "prevent mutual key lock".
- **Pointer speed ("DPI") steps**: 80, 160, 320, 640, 1280, 2560, 3000, 3500, 4000, 4500, 5000, 5500, 6000, 6500, 7000 by default -
  freely editable and extendable; after the highest step it wraps back
  to the lowest. The steps scale the pointer movement of the device.
- **Prevent mutual key lock** (per device, default off): when two keys
  drive the same direction axis (like a=left, d=right), the newest
  input wins and the older one resumes when the newer key is released
  - instead of both cancelling out and the character stopping. It can
  also be toggled by a mapped key.
- **Per application profiles**: when a configured program runs, its
  profile is applied automatically (by process name, works on X11 and
  Wayland). Without a matching program: keep the last profile
  (default), fall back to the hardware standard, or load a fixed
  default preset.
- **Auto load on connect**: when a device is plugged in, its last used
  profile loads automatically.
- **System tray**: right click opens one profile menu per device for
  the quick switch, "Open remapper" and "Quit". Closing the GUI window
  changes nothing - only the tray quits the program.
- **Notifications**: profile switches and anti-lock toggles show a
  silent 3 second notification with the profile and device name.
- **Exit behaviour** (setting): every key gets its standard function
  back when the program stops (default), or the last mapping stays.

## No root, minimal resources

The remapping core is written **from scratch in Rust with zero
dependencies** (a 0.5 MB static-ish binary): reading evdev, the state
machine and writing uinput are implemented directly against the kernel
ABI. Devices without a profile are never even grabbed; managed
threads wake 40 times per second for microseconds. On a two core /
1 GB machine the daemon is practically invisible.

At run time the program needs **no root** and only writes into user
folders. The input access (`/dev/input` + `/dev/uinput`) is granted by
a udev rule - the one system change the installation makes, together
with the optional OpenRazer installation.

## Installation

### Packages (Debian, Ubuntu, Fedora, Arch)

```sh
sudo apt install "./Key_Remapper_Ultra_Debian.deb"     # Debian 12+
sudo apt install "./Key_Remapper_Ultra_Ubuntu.deb"     # Ubuntu 24.04+ / Mint
sudo dnf install "./Key_Remapper_Ultra_Fedora.rpm"     # Fedora 40+
sudo pacman -U "Key_Remapper_Ultra_Arch.pkg.tar.zst"   # Arch / Manjaro
```

The installer installs the udev rule and **OpenRazer** (best effort,
as documented upstream - only relevant for Razer hardware) and asks
you to log out and back in once so the input access applies.

**ARM (aarch64)**: `Key_Remapper_Ultra_Debian_ARM64.deb` and
`Key_Remapper_Ultra_Ubuntu_ARM64.deb` cover Raspberry Pi 5 and every
arm64 Debian/Ubuntu machine.

**Flatpak**: install the ready bundle
`Key_Remapper_Ultra.flatpak` (`flatpak install --user "Key Remapper
Ultra.flatpak"`) - or from the local repo
`flatpak/build`. The Flatpak ships its own tray (a pure DBus
StatusNotifierItem implementation - no extra library needed, works
on KDE/Bazzite and every desktop with a StatusNotifierWatcher).

### From source

```sh
cargo build --release
sudo PREFIX=/usr ./install.sh          # or PREFIX=/usr/local without sudo rights to /usr
```

### Bazzite and SteamOS

Immutable systems should NOT layer system packages:

- **Bazzite (Fedora/Universal Blue based)**: use the Flatpak or the
  AppImage. OpenRazer is available as `ujust install-openrazer`.
- **SteamOS (Arch based, read-only /usr)**: use the AppImage from
  `/home` (everything outside /home is wiped by system updates).
  OpenRazer on SteamOS follows the community guide:
  https://daniele.tech/2022/12/how-to-get-openrazer-working-easily-on-steam-deck/

Both need the input access ONCE (uinput). In the Flatpak it comes with
`--device=all`; for the AppImage run the one time setup:

```sh
sudo cp ~/.config/key-remapper-ultra/../share/... # see below - simplest:
sudo sh -c 'echo "KERNEL==\"uinput\", SUBSYSTEM==\"misc\", TAG+=\"uaccess\", MODE=\"0660\"" > /etc/udev/rules.d/70-kru.rules && udevadm control --reload-rules && udevadm trigger'
```

On SteamOS this survives updates ONLY in `/home` - re-apply it after a
system update (a helper inside the GUI reminds you when access fails).

### Flatpak / AppImage build

```sh
# Flatpak (GNOME SDK 51; builds the Rust binary on the host first)
cargo build --release
flatpak run org.flatpak.Builder --force-clean --repo=flatpak/repo \
    flatpak/build flatpak/com.opencode.KeyRemapperUltra.json
flatpak build-bundle flatpak/repo "Key_Remapper_Ultra.flatpak" \
    com.opencode.KeyRemapperUltra stable

./appimage/make-appimage.sh   # needs appimagetool (auto-download)
```

## Usage

Start from the **application menu** (Key Remapper Ultra) or:

```sh
systemctl --user enable --now key-remapper-ultra   # start at every login
kru devices                                        # list devices + ids
kru template 1532:022b                             # auto profile from device keys
kru profiles 1532:022b                             # list its profiles
kru switch 1532:022b "My Gaming Setup"             # quick switch
kru keys 1532:022b                                 # all key names for profiles
kru export ~/backups/profiles                      # profiles -> folder
kru import ~/backups/profiles                      # folder -> profiles
kru status / kru stop
```

Profile `.txt` example:

```text
# Key Remapper Ultra profile v1
profile = Gaming
device = 1532:022B | Razer Tartarus V2
anti-lock = off

a = key:left
d = key:right
btn_side = combo:leftctrl+w ; hold:1000:dpi:next
f = hold:2000:profile:Media
leftctrl+g = text:gg
leftshift+leftalt+f1 = hold:1500:command:flameshot gui

[aliases]
btn_side = Push-to-talk

[dpi]
steps = 80,160,320,640,1280,2560,3000,3500,4000,4500,5000,5500,6000,6500,7000

[per-app]
firefox = Browsing
default = keep          # keep | hardware | <profile name>
```

## Requirements

- Linux with evdev/uinput (every modern distribution)
- x86_64 (packages) or a Rust toolchain for other architectures
- GUI/tray: `python3-gi`, `gir1.2-gtk-3.0`; tray:
  `gir1.2-ayatanaappindicator3-0.1`; notifications: `libnotify-bin`
- The daemon itself needs nothing but the kernel

## Security and privacy

- No root at run time; user folders only.
- The control socket (`$XDG_RUNTIME_DIR/key-remapper-ultra.sock`) is
  user-only by default (runtime dir permissions).
- Profiles, settings and state live in `~/.config/key-remapper-ultra`.
- Nothing phones home; the program has no network functionality.

## The "Made with Open Code (AI)" standard

Projects by author Open Code (AI) with co-author @FriendlyHacker
follow this self-imposed standardized norm and are therefore easily
combinable.

## License

CC0 1.0 Universal - no copyright, freely usable (see LICENSE).
Author: Open Code (AI) with @FriendlyHacker.

---

<!-- merged subproject readme: Windows -->

# Key Remapper Ultra for Windows

Made with Open Code (AI) for the world

> **Status: Early Alpha, Testing needed, Bug reports welcome, Commits appreciated**
> The complete program (remapping core,
> tray, main window with the visual profile editor, installer) is
> built, type checked and packaged. Real hardware tests (hooks,
> SendInput, tray) happen on Windows machines now. Reports are welcome.


*This Program has* **NO COPYRIGHT** *protection and is* **FREE TO USE** *for*
*everyone!*
*Feel free to use it however you want!*

*But think of: Supporting* **this original** *and committing code to it for*
*making it better will make* **EVERYBODY** *profit.*
*To copy and improve this program just for yourself is fine too but egoistic.*



**The aim of this program:** Making the best key remapper ever seen since razer synapse but lightweight, without the need of online services, free and open yource without any copyright for everyone on every system!
You do want to help with development? Feel free to help whenever and however you want to!



This program is made for all those who want to get rid of annoying bloat software like razer synapse and for those who might need a software capable of devices of different manufacturers all at once.
This Program also is for those who want to make even normal hardware feel like high end gaming hardware with all its features.
It is also made for those missing keyboard shortcuts of linux under windows or macOS or shortcuts from windows on linux and so on.


For RGB hardware I highly recommend OpenRGB ( https://openrgb.org/ ) as an alternative to e.g. razer chroma. For things like a music visualizer or other andvanced features you might want to check out OpenRGB SDK ( https://openrgb.org/sdk.html ).

## What it does

The SAME program as the Linux version - same engine, same `.txt`
profiles, written from scratch in Rust with zero dependencies:

- **Multiple profiles per device**, stored as plain `.txt` files in
  `%APPDATA%\key-remapper-ultra\profiles` - portable: a profile
  written on Linux or macOS works here unchanged (and the other way
  round). Export/import via a fixed folder
  (`Documents\key-remapper-ultra`).
- **Visual profile editor**: every key in a list, per key the alias,
  the press action, the hold time + hold action; combination rules,
  anti-lock, DPI steps and per-app rules - no hand editing needed.
- **Triggers and actions**: press, hold for N milliseconds, key
  combinations, combination held for N milliseconds; actions: a key,
  a combination, text, wheel steps, profile switch, pointer speed
  ("DPI") steps, programs, files, scripts, commands, custom input.
- **Per application profiles**: the rules of the active profile
  decide (by foreground process name, works everywhere).
- **System tray**: one profile menu per device for the quick switch,
  "Open remapper", "Stop the remapper". Closing the window changes
  nothing - only the tray quits the program (project rule).
- **Autostart switch** in the main window (current user, no admin).
- **Exit behaviour**: every key gets its standard function back when
  the program stops (default), or the last mapping stays.

## How it works without administrator rights

Reading: low level keyboard/mouse hooks (`WH_KEYBOARD_LL` /
`WH_MOUSE_LL`) - a normal user session API. Writing: `SendInput`.
Device detection: the raw input device list (vendor/product ids).
Per-app detection: the foreground window's process name - sharper
than the Linux process scan.

**The active device model (v0.1.0):** low level hooks carry no
device id - blocking input of ONE single device is only possible
with a kernel driver (and therefore administrator rights). This
program instead applies **the profile of the device you last used**:
the moment you touch another device, its profile takes over. For a
gaming keypad + a normal keyboard that behaves exactly like the
Linux version - full per-device blocking without a driver is the
documented roadmap item.

## Installation

`Key_Remapper_Ultra_Install.exe` (in `packages/`) - a signed
self-extracting installer:

- installs to `C:\Program Files\Key Remapper Ultra` (or per user with
  `-CurrentUser`),
- creates the Start Menu shortcut,
- registers the uninstaller (Control Panel / Settings > Apps),
- no firewall exception: the program has no network functionality,
- project specific self-signed code signing certificate (per the
  project standard); the first start may ask Windows to trust it.

Uninstall keeps your profiles (`%APPDATA%\key-remapper-ultra`).

### From source

Cross building works on any Linux with the Rust toolchain and
mingw-w64 (`apt download gcc-mingw-w64-x86-64-win32
binutils-mingw-w64-x86-64 mingw-w64-x86-64-dev`), then:

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

## Usage

Start from the **Start Menu**. The tray icon (bottom right) is the
control centre: right click for one profile menu per device, the
main window ("Open remapper") holds the visual editor, template
creation ("New profile from device"), export/import and the settings.

Profile `.txt` example (identical format on every platform):

```text
# Key Remapper Ultra profile v1
profile = Gaming
device = 1532:022B | Razer Tartarus V2
anti-lock = off

a = key:left
d = key:right
btn_side = combo:leftctrl+w ; hold:1000:dpi:next
f = hold:2000:profile:Media
leftctrl+g = text:gg

[aliases]
btn_side = Push-to-talk

[dpi]
steps = 80,160,320,640,1280

[per-app]
firefox.exe = Browsing
default = keep          # keep | hardware | <profile name>
```

## Requirements

- Windows 10 / 11, x64
- No administrator rights for the program itself (the installer's
  `Program Files` target asks once; `-CurrentUser` avoids even that)

## Security and privacy

- No admin rights, no drivers, no services.
- Profiles, settings and state live in `%APPDATA%\key-remapper-ultra`.
- Nothing phones home; the program has no network functionality.

## The "Made with Open Code (AI)" standard

Projects by author Open Code (AI) with co-author @FriendlyHacker
follow this self-imposed standardized norm and are therefore easily
combinable.

## License

CC0 1.0 Universal - no copyright, freely usable (see LICENSE).
Author: Open Code (AI) with @FriendlyHacker.

---

<!-- merged subproject readme: macOS -->

# Key Remapper Ultra for macOS

Made with Open Code (AI) for the world

> **Status: Early Alpha, Testing needed, Bug reports welcome, Commits appreciated**
> The complete program (remapping core,
> event tap, menu bar tray, notifications) is written and type checked
> (`cargo check --target aarch64-apple-darwin`, zero warnings). The
> binary and the .app bundle build on any Mac with ONE command; real
> hardware tests happen there now. Reports are welcome.


*This Program has* **NO COPYRIGHT** *protection and is* **FREE TO USE** *for*
*everyone!*
*Feel free to use it however you want!*

*But think of: Supporting* **this original** *and committing code to it for*
*making it better will make* **EVERYBODY** *profit.*
*To copy and improve this program just for yourself is fine too but egoistic.*



**The aim of this program:** Making the best key remapper ever seen since razer synapse but lightweight, without the need of online services, free and open yource without any copyright for everyone on every system!
You do want to help with development? Feel free to help whenever and however you want to!



This program is made for all those who want to get rid of annoying bloat software like razer synapse and for those who might need a software capable of devices of different manufacturers all at once.
This Program also is for those who want to make even normal hardware feel like high end gaming hardware with all its features.
It is also made for those missing keyboard shortcuts of linux under windows or macOS or shortcuts from windows on linux and so on.


For RGB hardware I highly recommend OpenRGB ( https://openrgb.org/ ) as an alternative to e.g. razer chroma. For things like a music visualizer or other andvanced features you might want to check out OpenRGB SDK ( https://openrgb.org/sdk.html ).



## What it does

The SAME program as the Linux and Windows versions - same engine,
same `.txt` profiles, written from scratch in Rust with zero
dependencies:

- **Multiple profiles per device**, stored as plain `.txt` files in
  `~/Library/Application Support/key-remapper-ultra/profiles` -
  portable between all three platforms.
- **Triggers and actions**: press, hold for N milliseconds, key
  combinations, combination held for N milliseconds; actions: a key,
  a combination, text, wheel steps, profile switch, pointer speed
  ("DPI") steps, programs, files, scripts, commands, custom input.
- **Menu bar tray** (the control centre, per project rule): one
  profile menu per device for the quick switch, "Open profiles
  folder" (Finder), "Stop the remapper".
- **Per application profiles**: the rules of the active profile
  decide (by frontmost application name).
- **Notifications**: silent, best effort (tray state always current).
- **Faceless app**: LSUIElement - no Dock icon, only the menu bar.

**Editor on v0.1.0:** profiles are readable `.txt` files (the tray
opens their folder); the visual editor is the Linux GUI's feature and
is planned for this port.

## How it works without administrator rights

Reading and blocking: a session wide `CGEventTap`. Writing:
`CGEventPost`. Device detection: `IOHIDManager` (vendor/product).
Per-app detection: `NSWorkspace`'s frontmost application.

**The one permission needed** (instead of admin rights): **Accessi-
bility** - System Settings > Privacy & Security > Accessibility >
allow "Key Remapper Ultra". The program tells you when it is missing.

**The active device model (v0.1.0):** a session event tap carries no
device id - blocking input of ONE single device is not possible with
the public APIs. This program instead applies **the profile of the
device you last used** (via IOHIDManager attribution): touch another
device and its profile takes over.

## Installation

Build on any Mac (Xcode Command Line Tools + Rust) with ONE command:

```sh
bash packaging/mac-build.sh
```

It builds the binary and assembles `packages/Key Remapper Ultra.app`
+ `packages/Key Remapper Ultra-0.1.0-macos.zip` (the local
macos-package-builder does the bundle work). The signed `.dmg` is
the optional second step: `packages/make-dmg.sh`.

First start: allow the Accessibility permission (see above), then
double click the .app - the "KRU" item appears in the menu bar.

## Profile example (identical on every platform)

```text
# Key Remapper Ultra profile v1
profile = Gaming
device = 1532:022B | Razer Tartarus V2
anti-lock = off

a = key:left
d = key:right
btn_side = combo:leftctrl+w ; hold:1000:dpi:next
f = hold:2000:profile:Media
leftctrl+g = text:gg

[aliases]
btn_side = Push-to-talk

[dpi]
steps = 80,160,320,640,1280

[per-app]
safari = Browsing
default = keep          # keep | hardware | <profile name>
```

## Requirements

- macOS 12+ (Monterey), Apple Silicon (aarch64)
- The Accessibility permission (one click, no admin)

## Security and privacy

- No administrator rights, no drivers, no services.
- Profiles and settings live in
  `~/Library/Application Support/key-remapper-ultra`.
- Nothing phones home; the program has no network functionality.

## The "Made with Open Code (AI)" standard

Projects by author Open Code (AI) with co-author @FriendlyHacker
follow this self-imposed standardized norm and are therefore easily
combinable.

## License

CC0 1.0 Universal - no copyright, freely usable (see LICENSE).
Author: Open Code (AI) with @FriendlyHacker.

---
