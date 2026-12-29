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
