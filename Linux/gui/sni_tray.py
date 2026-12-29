# Made with Open Code (AI) for the world
"""Pure Python system tray for Key Remapper Ultra (no AppIndicator lib).

Speaks the freedesktop StatusNotifierItem protocol (org.kde.StatusNotifierItem)
plus the com.canonical.dbusmenu menu protocol directly over DBus with Gio.
Used as the tray backend whenever the Ayatana/AppIndicator library is not
installed (for example inside the Flatpak, which ships GTK but no
libayatana-appindicator). Works on KDE Plasma, and on every desktop with a
StatusNotifierWatcher (XFCE with the status tray plugin, MATE, Budgie...).

The menu is a neutral tree of dicts; the GTK window builds the very same
tree for its Gtk.Menu, so both backends always show identical entries:

    {"kind": "device", "label": "Device name",
     "children": [{"label": "Profile", "check": True, "action": callable}]},
    {"kind": "sep"},
    {"kind": "item", "label": "Open remapper", "action": callable},
"""

import os

import gi

gi.require_version("Gtk", "3.0")
gi.require_version("GdkPixbuf", "2.0")
from gi.repository import Gio, GLib, GdkPixbuf  # noqa: E402

SNI_IFACE = "org.kde.StatusNotifierItem"
SNI_PATH = "/StatusNotifierItem"
MENU_IFACE = "com.canonical.dbusmenu"
MENU_PATH = "/MenuBar"
WATCHER = "org.kde.StatusNotifierWatcher"

NODE_INFO = Gio.DBusNodeInfo.new_for_xml("""
<node>
  <interface name="org.kde.StatusNotifierItem">
    <method name="Activate">
      <arg type="i" direction="in" name="x"/><arg type="i" direction="in" name="y"/>
    </method>
    <method name="SecondaryActivate">
      <arg type="i" direction="in" name="x"/><arg type="i" direction="in" name="y"/>
    </method>
    <method name="Scroll">
      <arg type="i" direction="in" name="delta"/>
      <arg type="s" direction="in" name="orientation"/>
    </method>
    <property type="s" name="Category" access="read"/>
    <property type="s" name="Id" access="read"/>
    <property type="s" name="Title" access="read"/>
    <property type="s" name="Status" access="read"/>
    <property type="s" name="IconName" access="read"/>
    <property type="s" name="AttentionIconName" access="read"/>
    <property type="s" name="OverlayIconName" access="read"/>
    <property type="b" name="ItemIsMenu" access="read"/>
    <property type="o" name="Menu" access="read"/>
    <property type="(sa(ii)ss)" name="ToolTip" access="read"/>
    <property type="ai" name="IconPixmap" access="read"/>
    <property type="ai" name="AttentionIconPixmap" access="read"/>
    <signal name="NewTitle"/>
    <signal name="NewIcon"/>
    <signal name="NewStatus"><arg type="s" name="status"/></signal>
    <signal name="NewToolTip"/>
    <signal name="NewMenu"/>
  </interface>
  <interface name="com.canonical.dbusmenu">
    <method name="GetLayout">
      <arg type="i" direction="in" name="parentId"/>
      <arg type="i" direction="in" name="recursionDepth"/>
      <arg type="as" direction="in" name="propertyNames"/>
      <arg type="u" direction="out" name="revision"/>
      <arg type="(ia{sv}av)" direction="out" name="layout"/>
    </method>
    <method name="GetGroupProperties">
      <arg type="ai" direction="in" name="ids"/>
      <arg type="as" direction="in" name="propertyNames"/>
      <arg type="a(ia{sv})" direction="out" name="properties"/>
    </method>
    <method name="GetProperty">
      <arg type="i" direction="in" name="id"/><arg type="s" direction="in" name="name"/>
      <arg type="v" direction="out" name="value"/>
    </method>
    <method name="Event">
      <arg type="i" direction="in" name="id"/>
      <arg type="s" direction="in" name="eventId"/>
      <arg type="v" direction="in" name="data"/>
      <arg type="u" direction="in" name="timestamp"/>
    </method>
    <method name="AboutToShow">
      <arg type="i" direction="in" name="id"/>
      <arg type="b" direction="out" name="needUpdate"/>
    </method>
    <property type="u" name="Version" access="read"/>
  </interface>
  <interface name="org.freedesktop.DBus.Properties">
    <method name="Get">
      <arg type="s" direction="in" name="interface"/>
      <arg type="s" direction="in" name="property"/>
      <arg type="v" direction="out" name="value"/>
    </method>
    <method name="GetAll">
      <arg type="s" direction="in" name="interface"/>
      <arg type="a{sv}" direction="out" name="properties"/>
    </method>
    <method name="Set">
      <arg type="s" direction="in" name="interface"/>
      <arg type="s" direction="in" name="property"/>
      <arg type="v" direction="in" name="value"/>
    </method>
  </interface>
</node>
""")


def pixbuf_to_argb(pixbuf):
    """GdkPixbuf (RGBA, 8 bit) -> flat big endian ARGB list for IconPixmap."""
    width, height = pixbuf.get_width(), pixbuf.get_height()
    pixels = pixbuf.get_pixels()
    rowstride = pixbuf.get_rowstride()
    has_alpha = pixbuf.get_has_alpha()
    out = []
    for y in range(height):
        row = pixels[y * rowstride:(y + 1) * rowstride]
        for x in range(width):
            base = x * (4 if has_alpha else 3)
            r, g, b = row[base], row[base + 1], row[base + 2]
            a = row[base + 3] if has_alpha else 255
            out += [a, r, g, b]
    # SNI wire format: one flat int array [width, height, ARGB bytes ...]
    return [width, height] + out


def load_icon_pixmap(paths, size=32):
    """Render the first existing icon file to an ARGB pixmap (or None)."""
    for path in paths:
        if path and os.path.isfile(path):
            try:
                pixbuf = GdkPixbuf.Pixbuf.new_from_file_at_scale(
                    path, size, size, True)
                return pixbuf_to_argb(pixbuf)
            except GLib.Error:
                continue
    return None


class SniTray(object):
    """Registers the app as a StatusNotifierItem on the session bus.

    tree_provider: callable returning the current menu tree (see module doc).
    icon_paths:    candidate icon files for IconPixmap.
    on_activate:   callable for a plain left click (ItemIsMenu is True, so
                   most hosts show the menu instead of calling this).
    """

    def __init__(self, tree_provider, title, icon_paths, on_activate=None,
                 bus=None, register=True, id_name="key-remapper-ultra"):
        self.tree_provider = tree_provider
        self.title = title
        self.icon_paths = list(icon_paths)
        self.on_activate = on_activate
        self.id_name = id_name
        self.revision = 1
        self.nodes = {}          # dbusmenu id -> (label, kind, check, action)
        self.children = {}       # dbusmenu id -> [child ids]
        self.disabled = set()    # dbusmenu ids that are greyed out
        self.connection = bus or Gio.bus_get_sync(Gio.BusType.SESSION, None)
        self._register_objects()
        if register:
            self.register()

    # ------------------------------------------------------------ DBus setup
    def _register_objects(self):
        interfaces = {info.name: info for info in NODE_INFO.interfaces}
        properties = interfaces["org.freedesktop.DBus.Properties"]
        self.connection.register_object(
            SNI_PATH, interfaces[SNI_IFACE], self._dispatch)
        self.connection.register_object(SNI_PATH, properties, self._dispatch)
        self.connection.register_object(
            MENU_PATH, interfaces[MENU_IFACE], self._dispatch)
        self.connection.register_object(MENU_PATH, properties, self._dispatch)

    def _dispatch(self, _conn, _sender, _path, iface, method, params,
                  invocation):
        """One dispatcher for every interface we export (deterministic,
        no reliance on GIO's automatic property marshalling)."""
        if iface == "org.freedesktop.DBus.Properties":
            self._properties_call(method, params, invocation)
        elif iface == SNI_IFACE:
            self._sni_call(_conn, _sender, _path, _path, method, params, invocation)
        elif iface == MENU_IFACE:
            self._menu_call(_conn, _sender, _path, _path, method, params, invocation)

    def register(self):
        """Say hello to the StatusNotifierWatcher (icon appears in the panel).

        Asynchronous on purpose: never block the main loop, so the host can
        call back into our properties while it processes the registration.
        """
        try:
            self.connection.call(
                WATCHER, "/StatusNotifierWatcher", WATCHER,
                "RegisterStatusNotifierItem",
                GLib.Variant("(s)", (self.connection.get_unique_name(),)),
                GLib.VariantType("()"), Gio.DBusCallFlags.NONE, -1, None,
                None, None)
            return True
        except GLib.Error:
            return False

    def unregister(self):
        try:
            self.connection.call(
                WATCHER, "/StatusNotifierWatcher", WATCHER,
                "UnRegisterStatusNotifierItem",
                GLib.Variant("(s)", (self.connection.get_unique_name(),)),
                None, Gio.DBusCallFlags.NONE, -1, None, None, None)
        except GLib.Error:
            pass

    # ------------------------------------------------------------- menu tree
    def _build_ids(self):
        """Flatten the tree into dbusmenu ids (root menu = 0)."""
        self.nodes = {0: ("", "root", None, None)}
        self.children = {0: []}
        counter = [1]

        def add(parent_id, entry):
            node_id = counter[0]
            counter[0] += 1
            label = entry.get("label", "")
            if entry.get("kind") == "sep":
                self.nodes[node_id] = (label, "separator", None, None)
            else:
                self.nodes[node_id] = (label, "standard",
                                       entry.get("check"), entry.get("action"))
                if entry.get("disabled"):
                    self.disabled.add(node_id)
                else:
                    self.disabled.discard(node_id)
            self.children[node_id] = []
            self.children[parent_id].append(node_id)
            for child in entry.get("children", []):
                add(node_id, child)

        for entry in (self.tree_provider() or []):
            add(0, entry)
        self.revision += 1

    def _layout(self, node_id, depth):
        label, kind, check, _action = self.nodes[node_id]
        props = {
            "type": GLib.Variant("s", "separator" if kind == "separator"
                                 else "standard"),
            "label": GLib.Variant("s", label.replace("_", "")),
            "enabled": GLib.Variant("b", node_id not in self.disabled),
            "visible": GLib.Variant("b", True),
        }
        if kind == "separator":
            props.pop("label")
        if check is not None:
            props["toggle-type"] = GLib.Variant("s", "checkmark")
            props["toggle-state"] = GLib.Variant("i", 1 if check else 0)
        kids = self.children.get(node_id, [])
        if kids:
            props["children-display"] = GLib.Variant("s", "submenu")
        child_variants = []
        if depth != 0:
            for child in kids:
                child_variants.append(
                    GLib.Variant("(ia{sv}av)", self._layout(child, depth - 1)))
        return (node_id, props, child_variants)

    # ---------------------------------------------------------- SNI dispatch
    def _sni_call(self, _conn, _sender, _path, _iface, method, params,
                  invocation):
        if method == "Activate":
            if self.on_activate:
                GLib.idle_add(self.on_activate)
        elif method == "SecondaryActivate":
            if self.on_activate:
                GLib.idle_add(self.on_activate)
        invocation.return_value(GLib.Variant("()", ()))

    def _menu_call(self, _conn, _sender, _path, _iface, method, params,
                   invocation):
        if method == "GetLayout":
            parent, depth, _names = params.unpack()
            self._build_ids()
            layout = self._layout(parent if parent in self.nodes else 0, depth)
            invocation.return_value(GLib.Variant(
                "(u(ia{sv}av))", (self.revision, layout)))
        elif method == "GetGroupProperties":
            ids, _names = params.unpack()
            self._build_ids()
            group = []
            for node_id in ids:
                if node_id in self.nodes:
                    _layout = self._layout(node_id, 0)
                    group.append((node_id, _layout[1]))
            invocation.return_value(GLib.Variant("a(ia{sv})", group))
        elif method == "GetProperty":
            node_id, name = params.unpack()
            self._build_ids()
            value = self._layout(node_id, 0)[1].get(name,
                                                    GLib.Variant("v", GLib.Variant("s", "")))
            invocation.return_value(GLib.Variant("v", value))
        elif method == "Event":
            node_id, event_id, _data, _timestamp = params.unpack()
            if event_id == "clicked" and node_id in self.nodes:
                action = self.nodes[node_id][3]
                if action:
                    GLib.idle_add(action)
            invocation.return_value(GLib.Variant("()", ()))
        elif method == "AboutToShow":
            invocation.return_value(GLib.Variant("(b)", (True,)))

    def _property_values(self):
        pixmap = load_icon_pixmap(self.icon_paths)
        return {
            "Category": GLib.Variant("s", "Hardware"),
            "Id": GLib.Variant("s", self.id_name),
            "Title": GLib.Variant("s", self.title),
            "Status": GLib.Variant("s", "Active"),
            "IconName": GLib.Variant("s", "input-keyboard"),
            "AttentionIconName": GLib.Variant("s", ""),
            "OverlayIconName": GLib.Variant("s", ""),
            "ItemIsMenu": GLib.Variant("b", True),
            "Menu": GLib.Variant("o", MENU_PATH),
            "ToolTip": GLib.Variant("(sa(ii)ss)",
                                    ("input-keyboard", [], self.title, "")),
            "IconPixmap": GLib.Variant("ai", pixmap or []),            "AttentionIconPixmap": GLib.Variant("ai", []),
            "Version": GLib.Variant("u", 2),
        }

    def _properties_call(self, method, params, invocation):
        if method == "Get":
            _iface, name = params.unpack()
            value = self._property_values().get(name)
            if value is None:
                invocation.return_dbus_error(
                    "org.freedesktop.DBus.Error.InvalidArgs",
                    "No such property: %s" % name)
                return
            invocation.return_value(
                GLib.Variant("(v)", (GLib.Variant("v", value),)))
        elif method == "GetAll":
            _iface = params.unpack()
            invocation.return_value(GLib.Variant(
                "(a{sv})", ({name: GLib.Variant("v", value)
                             for name, value in self._property_values().items()},)))
        elif method == "Set":
            invocation.return_dbus_error(
                "org.freedesktop.DBus.Error.PropertyReadOnly",
                "Properties are read only")
