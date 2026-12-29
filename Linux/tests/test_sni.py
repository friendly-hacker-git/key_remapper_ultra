# Made with Open Code (AI) for the world
"""Tests for the pure DBus StatusNotifierItem tray (gui/sni_tray.py).

Run:  python3 tests/test_sni.py
Needs a session bus (any desktop). The last block registers the icon in
the REAL panel for about four seconds and unregisters it again.

All DBus calls are asynchronous and pumped through the main context:
a synchronous call to our own object would deadlock (the handler needs
the very loop that is blocked).
"""
import os
import sys
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                "..", "gui"))

import gi  # noqa: E402

gi.require_version("Gtk", "3.0")
from gi.repository import Gio, GLib  # noqa: E402

import sni_tray  # noqa: E402

passed, failed = [], []


def check(label, condition):
    (passed if condition else failed).append(label)
    print(("OK   " if condition else "FAIL ") + label, flush=True)


def pump(seconds=1.0):
    end = time.time() + seconds
    while time.time() < end:
        GLib.MainContext.default().iteration(False)


def flat(value):
    """Recursively turn GLib variants into plain Python values."""
    if isinstance(value, GLib.Variant):
        return flat(value.unpack())
    if isinstance(value, tuple):
        return tuple(flat(item) for item in value)
    if isinstance(value, list):
        return [flat(item) for item in value]
    if isinstance(value, dict):
        return {key: flat(item) for key, item in value.items()}
    return value


def call(bus, dest, path, iface, method, params, reply_type=None):
    """Asynchronous call with a pumped wait - returns the result or None."""
    box = {}

    def done(_source, result, _user):
        try:
            box["reply"] = bus.call_finish(result)
        except GLib.Error as error:
            box["error"] = error

    bus.call(dest, path, iface, method, params, reply_type,
             Gio.DBusCallFlags.NONE, -1, None, done, None)
    end = time.time() + 5
    while "reply" not in box and "error" not in box and time.time() < end:
        GLib.MainContext.default().iteration(False)
    return flat(box.get("reply"))


def get_property(bus, dest, path, iface, prop):
    answer = call(bus, dest, path, "org.freedesktop.DBus.Properties", "Get",
                  GLib.Variant("(ss)", (iface, prop)), GLib.VariantType("(v)"))
    return answer[0] if answer else None


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    icon = os.path.join(here, "..", "gui", "kru-icon.svg")

    fired = {"switch": False, "open": False, "quit": False, "activate": False}
    tree = [
        {"kind": "device", "label": "Test Keyboard", "children": [
            {"label": "Gaming", "check": True,
             "action": lambda: fired.__setitem__("switch", True)},
            {"label": "Media", "check": False,
             "action": lambda: fired.__setitem__("switch", True)},
        ]},
        {"kind": "sep"},
        {"kind": "item", "label": "Open remapper",
         "action": lambda: fired.__setitem__("open", True)},
        {"kind": "item", "label": "Quit",
         "action": lambda: fired.__setitem__("quit", True)},
    ]

    tray = sni_tray.SniTray(
        tree_provider=lambda: tree, title="Key Remapper Ultra Test",
        icon_paths=[icon],
        on_activate=lambda: fired.__setitem__("activate", True),
        register=False)
    bus = tray.connection
    name = bus.get_unique_name()

    # ---- properties of the item
    title = get_property(bus, name, sni_tray.SNI_PATH, sni_tray.SNI_IFACE, "Title")
    check("item title", title == "Key Remapper Ultra Test")
    is_menu = get_property(bus, name, sni_tray.SNI_PATH, sni_tray.SNI_IFACE, "ItemIsMenu")
    check("item is menu type", is_menu is True)
    menu_path = get_property(bus, name, sni_tray.SNI_PATH, sni_tray.SNI_IFACE, "Menu")
    check("menu points to dbusmenu", menu_path == sni_tray.MENU_PATH)
    pixmap = get_property(bus, name, sni_tray.SNI_PATH, sni_tray.SNI_IFACE, "IconPixmap")
    check("icon pixmap rendered", bool(pixmap and pixmap[0] > 0))

    # ---- dbusmenu layout
    answer = call(bus, name, sni_tray.MENU_PATH, sni_tray.MENU_IFACE,
                  "GetLayout", GLib.Variant("(iias)", (0, -1, [])),
                  GLib.VariantType("(u(ia{sv}av))"))
    root = answer[1]
    check("root is the menu", root[0] == 0)
    children = root[2]
    check("top level has 4 entries", len(children) == 4)
    device = children[0]
    dev_props = device[1]
    check("device has submenu",
          dev_props.get("children-display") == "submenu")
    profile = device[2][0]
    check_props = profile[1]
    check("active profile is checked", check_props.get("toggle-state") == 1)
    quit_node = children[3]
    check("quit entry present", quit_node[1].get("label") == "Quit")

    # ---- events trigger the actions
    call(bus, name, sni_tray.MENU_PATH, sni_tray.MENU_IFACE, "Event",
         GLib.Variant("(isvu)", (profile[0], "clicked", GLib.Variant("i", 0), 0)))
    pump(0.4)
    check("profile switch fired", fired["switch"])
    call(bus, name, sni_tray.MENU_PATH, sni_tray.MENU_IFACE, "Event",
         GLib.Variant("(isvu)", (quit_node[0], "clicked", GLib.Variant("i", 0), 0)))
    pump(0.4)
    check("quit fired", fired["quit"])
    call(bus, name, sni_tray.SNI_PATH, sni_tray.SNI_IFACE, "Activate",
         GLib.Variant("(ii)", (0, 0)))
    pump(0.4)
    check("activate fired", fired["activate"])

    # ---- live registration in the real panel (about four seconds)
    check("registration request sent", tray.register())
    listed = False
    for _ in range(15):
        answer = call(
            bus, "org.kde.StatusNotifierWatcher", "/StatusNotifierWatcher",
            "org.freedesktop.DBus.Properties", "Get",
            GLib.Variant("(ss)", ("org.kde.StatusNotifierWatcher",
                                  "RegisteredStatusNotifierItems")),
            GLib.VariantType("(v)"))
        if answer and any(
                entry == name or entry.startswith(name + "/")
                for entry in answer[0]):
            listed = True
            break
        pump(0.2)
    check("watcher lists the item", listed)
    pump(4.0)  # the icon is visible in the panel for a moment
    tray.unregister()
    print("\n%d passed, %d failed" % (len(passed), len(failed)), flush=True)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
