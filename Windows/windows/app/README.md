# Key Remapper Ultra for Windows

Made with Open Code (AI) for the world

This program is made for all those who want to get rid of annoying bloat software like razer synapse and for those who might need a software capable of devices of different manufacturers all at once. This Program also is for those who want to make even normal hardware feel like high end gaming hardware with all its features. It is also made for those missing keyboard shortcuts of linux under Windows oder MacOS or shortcuts from Wi dows on Linux and so on.

For RGB hardware we highly recommend OpenRGB ( https://openrgb.org/ ) as an alternative to e.g. Razer Chroma. For Things like a music visualizer or other andvanced features you might want to check out OpenRGB SDK ( https://openrgb.org/sdk.html ).

> **Status: planned (skeleton)** - the shared remapping core and the
> complete requirement list are finished on the Linux side; this port
> starts in the next session.

## Plan (no administrator rights at run time)

- Same Rust core (`kru-core` from the Linux project: profiles, rules,
  the engine - it is platform independent and written from scratch).
- Windows backend instead of evdev/uinput:
  * reading: low level keyboard/mouse hooks (`SetWindowsHookEx`
    WH_KEYBOARD_LL / WH_MOUSE_LL) - works as a normal user,
  * injecting: `SendInput` - works as a normal user,
  * per-app detection: foreground window process
    (`GetForegroundWindow` + process name) - sharper than the Linux
    process scan,
  * tray: system tray with one profile menu per device, right click:
    "Open remapper" / "Quit" (taskbar rule from the specification),
  * notifications: toast without sound, 3 seconds, profile + device.
- Installer: setup.exe with matching uninstaller, self signed code
  signing certificate, no firewall exceptions needed (no network).
- The OpenRazer step does not apply (OpenRGB is the Windows
  recommendation, see the intro text above).

## Folders (next session)

```
src/core/        copied + shared from the Linux project (identical crate)
src/windows/     hooks, SendInput, tray, toasts
packaging/       build.json for the package-builder (exe + uninstaller)
project_infos/   README, LICENSE (CC0), preview
```

## The "Made with Open Code (AI)" standard

Projects by author Open Code (AI) with co-author @FriendlyHacker
follow this self-imposed standardized norm and are therefore easily
combinable.

## License

CC0 1.0 Universal. Author: Open Code (AI) with @FriendlyHacker.
