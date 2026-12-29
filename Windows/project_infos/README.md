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
