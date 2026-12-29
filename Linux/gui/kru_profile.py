# Made with Open Code (AI) for the world
"""Profile .txt handling for the Key Remapper Ultra GUI.

A faithful Python mirror of the Rust profile format (kru-core):
parse, validate and serialize the .txt profiles so the editor can
show and edit everything the daemon understands. If this module and
the Rust core ever disagree, the Rust side wins (the daemon reloads
and reports broken lines).
"""

DEFAULT_DPI_STEPS = [80, 160, 320, 640, 1280, 2560, 3000, 3500, 4000, 4500, 5000, 5500, 6000, 6500, 7000]

# Short key names -> Linux event codes (same table as kru-core keys.rs).
KEY_TABLE = {
    "esc": 1, "1": 2, "2": 3, "3": 4, "4": 5, "5": 6, "6": 7, "7": 8,
    "8": 9, "9": 10, "0": 11, "minus": 12, "equal": 13, "backspace": 14,
    "tab": 15, "q": 16, "w": 17, "e": 18, "r": 19, "t": 20, "y": 21,
    "u": 22, "i": 23, "o": 24, "p": 25, "leftbrace": 26, "rightbrace": 27,
    "enter": 28, "leftctrl": 29, "a": 30, "s": 31, "d": 32, "f": 33,
    "g": 34, "h": 35, "j": 36, "k": 37, "l": 38, "semicolon": 39,
    "apostrophe": 40, "grave": 41, "leftshift": 42, "backslash": 43,
    "z": 44, "x": 45, "c": 46, "v": 47, "b": 48, "n": 49, "m": 50,
    "comma": 51, "dot": 52, "slash": 53, "rightshift": 54,
    "kpasterisk": 55, "leftalt": 56, "space": 57, "capslock": 58,
    "f1": 59, "f2": 60, "f3": 61, "f4": 62, "f5": 63, "f6": 64,
    "f7": 65, "f8": 66, "f9": 67, "f10": 68, "numlock": 69,
    "scrolllock": 70, "kp7": 71, "kp8": 72, "kp9": 73, "kpminus": 74,
    "kp4": 75, "kp5": 76, "kp6": 77, "kpplus": 78, "kp1": 79, "kp2": 80,
    "kp3": 81, "kp0": 82, "kpdot": 83, "f11": 87, "f12": 88,
    "kpenter": 96, "rightctrl": 97, "kpslash": 98, "sysrq": 99,
    "rightalt": 100, "home": 102, "up": 103, "pageup": 104, "left": 105,
    "right": 106, "end": 107, "down": 108, "pagedown": 109, "insert": 110,
    "delete": 111, "mute": 113, "volumedown": 114, "volumeup": 115,
    "power": 116, "pause": 119, "leftmeta": 125, "rightmeta": 126,
    "compose": 127, "stop": 128, "again": 129, "props": 130, "undo": 131,
    "front": 132, "copy": 133, "open": 134, "paste": 135, "find": 136,
    "cut": 137, "help": 138, "menu": 139, "calc": 140, "setup": 141,
    "sleep": 142, "wakeup": 143, "file": 144, "sendfile": 145,
    "deletefile": 146, "xfer": 147, "prog1": 148, "prog2": 149,
    "www": 150, "msdos": 151, "coffee": 152, "direction": 153,
    "cyclewindows": 154, "mail": 155, "bookmarks": 156, "computer": 157,
    "back": 158, "forward": 159, "closecd": 160, "ejectcd": 161,
    "ejectclosecd": 162, "nextsong": 163, "playpause": 164,
    "previoussong": 165, "stopcd": 166, "record": 167, "rewind": 168,
    "phone": 169, "iso": 170, "config": 171, "homepage": 172,
    "refresh": 173, "exit": 174, "move": 175, "edit": 176,
    "scrollup": 177, "scrolldown": 178, "new": 181, "redo": 182,
    "f13": 183, "f14": 184, "f15": 185, "f16": 186, "f17": 187,
    "f18": 188, "f19": 189, "f20": 190, "f21": 191, "f22": 192,
    "f23": 193, "f24": 194, "playcd": 200, "pausecd": 201, "prog3": 202,
    "prog4": 203, "dashboard": 204, "suspend": 205, "close": 206,
    "play": 207, "fastforward": 208, "print": 210, "calendar": 212,
    "btn_0": 256, "btn_1": 257, "btn_2": 258, "btn_3": 259, "btn_4": 260,
    "btn_5": 261, "btn_6": 262, "btn_7": 263, "btn_8": 264, "btn_9": 265,
    "btn_left": 272, "btn_right": 273, "btn_middle": 274, "btn_side": 275,
    "btn_extra": 276, "btn_forward": 277, "btn_back": 278, "btn_task": 279,
    "btn_trigger": 288, "btn_thumb": 289, "btn_thumb2": 290, "btn_top": 291,
    "btn_top2": 292, "btn_pinkie": 293, "btn_base": 294, "btn_base2": 295,
    "btn_base3": 296, "btn_base4": 297, "btn_base5": 298, "btn_base6": 299,
    "btn_dead": 303, "btn_south": 304, "btn_a": 304, "btn_east": 305,
    "btn_b": 305, "btn_c": 306, "btn_north": 307, "btn_x": 307,
    "btn_west": 308, "btn_y": 308, "btn_z": 309, "btn_tl": 310,
    "btn_tr": 311, "btn_tl2": 312, "btn_tr2": 313, "btn_select": 314,
    "btn_start": 315, "btn_mode": 316, "btn_thumbl": 317,
    "btn_thumbr": 318, "btn_tool_pen": 320, "btn_tool_rubber": 321,
    "btn_tool_brush": 322, "btn_tool_pencil": 323, "btn_tool_airbrush": 324,
    "btn_tool_finger": 325, "btn_tool_mouse": 326, "btn_touch": 327,
    "btn_stylus": 330, "btn_stylus2": 331, "btn_dpad_up": 544,
    "btn_dpad_down": 545, "btn_dpad_left": 546, "btn_dpad_right": 547,
}
CODE_TO_NAME = {}
for _name, _code in KEY_TABLE.items():
    # The first entry of a code is the canonical name (aliases follow).
    CODE_TO_NAME.setdefault(_code, _name)

VERBS = {
    "key", "press", "combo", "keys", "text", "string", "scroll", "wheel",
    "joystick", "joy", "stick", "profile", "switch", "dpi", "speed",
    "antilock", "preventlock", "program", "app", "start", "file", "open",
    "script", "command", "cmd", "exec", "run", "custom", "input", "none",
    "disabled",
}
SCROLL_DIRS = {"up", "down", "left", "right", "click", "middle", "wheelclick"}
JOY_DIRS = {"up", "down", "left", "right", "upleft", "upright",
            "downleft", "downright"}


def key_code(name):
    """Key name -> code (accepts key_ prefix and raw numbers)."""
    text = str(name).strip().lower()
    if text.startswith("key_"):
        text = text[4:]
    if text.isdigit():
        return int(text)
    return KEY_TABLE.get(text)


def key_name(code):
    return CODE_TO_NAME.get(int(code), "key_%d" % int(code))


def parse_key_list(text):
    codes = []
    for part in str(text).split("+"):
        part = part.strip()
        if not part:
            continue
        code = key_code(part)
        if code is None:
            return None
        codes.append(code)
    return codes or None


def validate_action(text):
    """(ok, error) - checks one action exactly like the Rust core."""
    text = str(text).strip()
    if not text:
        return True, ""
    verb = text.split(":", 1)[0].strip().lower()
    if verb not in VERBS:
        # A bare key name is also a valid action.
        return (key_code(text) is not None,
                "unknown action (start with key:, combo:, text:, ...)") \
            if key_code(text) is None else (True, "")
    if verb in ("combo", "keys", "custom", "input"):
        if not parse_key_list(text.split(":", 1)[1] if ":" in text else ""):
            return False, "unknown key in the combination"
    if verb in ("scroll", "wheel"):
        arg = (text.split(":", 1)[1] if ":" in text else "").strip().lower()
        if arg not in SCROLL_DIRS:
            return False, "scroll direction must be up/down/left/right/click"
    if verb in ("joystick", "joy", "stick"):
        arg = (text.split(":", 1)[1] if ":" in text else "").strip().lower()
        arg = arg.replace(" ", "").replace("-", "")
        if arg not in JOY_DIRS:
            return False, "joystick direction must be up/down/left/right/..."
    if verb in ("text", "string", "program", "app", "start", "file", "open",
                "script", "command", "cmd", "exec", "run", "profile", "switch"):
        arg = text.split(":", 1)[1] if ":" in text else ""
        if not arg.strip() and verb not in ("none", "disabled"):
            return False, "the action needs a value after the colon"
    return True, ""


def validate_behavior(text):
    """(ok, error) - press:ACTION or hold:<ms>:ACTION."""
    text = str(text).strip()
    lower = text.lower()
    if lower.startswith("hold:"):
        rest = text[5:]
        if ":" not in rest:
            return False, "hold needs milliseconds AND an action (hold:500:key:b)"
        ms_text, action = rest.split(":", 1)
        if not ms_text.strip().isdigit() or int(ms_text) < 1:
            return False, "the hold time must be milliseconds (e.g. 500)"
        return validate_action(action.strip())
    if lower.startswith("press:"):
        return validate_action(text[6:].strip())
    return validate_action(text)


class ProfileError(ValueError):
    pass


class Profile(object):
    def __init__(self):
        self.name = ""
        self.vendor = 0
        self.product = 0
        self.device_name = ""
        self.anti_lock = False
        # code -> [ {"hold_ms": None|int, "action": "text"} ]
        self.key_rules = {}
        # [ {"keys": [codes], "hold_ms": None|int, "action": "text"} ]
        self.combo_rules = []
        self.aliases = {}   # code -> alias
        self.dpi_steps = list(DEFAULT_DPI_STEPS)
        self.app_rules = []  # [(process, profile)]
        self.app_default = "keep"

    # ------------------------------------------------------------ io
    @classmethod
    def parse(cls, text):
        profile = cls()
        section = ""
        for index, raw in enumerate(text.splitlines()):
            line = raw.split("#", 1)[0].strip()
            if not line:
                continue
            if line.startswith("[") and line.endswith("]"):
                section = line[1:-1].strip().lower()
                continue
            if "=" not in line:
                raise ProfileError("line %d: expected 'name = value'" % (index + 1))
            left, right = (part.strip() for part in line.split("=", 1))
            if section == "":
                if left.lower() == "profile":
                    profile.name = right
                elif left.lower() == "device":
                    try:
                        ids, _, name = right.partition("|")
                        vendor, product = ids.strip().split(":")
                        profile.vendor = int(vendor.strip(), 16)
                        profile.product = int(product.strip(), 16)
                        if name.strip():
                            profile.device_name = name.strip()
                    except ValueError:
                        raise ProfileError("line %d: device must look like 1532:022b" % (index + 1))
                elif left.lower() == "device.name":
                    profile.device_name = right
                elif left.lower() in ("anti-lock", "antilock"):
                    profile.anti_lock = right.lower() in ("on", "true", "yes", "1")
                elif "+" in left:
                    keys = parse_key_list(left)
                    if not keys or len(keys) < 2:
                        raise ProfileError("line %d: unknown keys in '%s'" % (index + 1, left))
                    hold_ms = None
                    action = right
                    if right.lower().startswith("hold:"):
                        rest = right[5:]
                        ms_text, action = rest.split(":", 1)
                        try:
                            hold_ms = int(ms_text)
                        except ValueError:
                            raise ProfileError(
                                "line %d: the hold time must be milliseconds" % (index + 1))
                    if action.lower().startswith("press:"):
                        action = action[6:].strip()
                    ok, error = validate_action(action.strip())
                    if not ok:
                        raise ProfileError("line %d: %s" % (index + 1, error))
                    profile.combo_rules.append(
                        {"keys": keys, "hold_ms": hold_ms, "action": action.strip()})
                else:
                    code = key_code(left)
                    if code is None:
                        raise ProfileError("line %d: unknown key '%s'" % (index + 1, left))
                    behaviors = []
                    for part in right.split(";"):
                        part = part.strip()
                        if not part:
                            continue
                        hold_ms = None
                        action = part
                        if part.lower().startswith("hold:"):
                            rest = part[5:]
                            ms_text, action = rest.split(":", 1)
                            try:
                                hold_ms = int(ms_text)
                            except ValueError:
                                raise ProfileError(
                                    "line %d: the hold time must be milliseconds" % (index + 1))
                        if action.lower().startswith("press:"):
                            action = action[6:].strip()
                        ok, error = validate_action(action.strip())
                        if not ok:
                            raise ProfileError("line %d: %s" % (index + 1, error))
                        behaviors.append({"hold_ms": hold_ms, "action": action.strip()})
                    if not behaviors:
                        raise ProfileError("line %d: key '%s' has no action" % (index + 1, left))
                    profile.key_rules[code] = behaviors
            elif section == "aliases":
                code = key_code(left)
                if code is None:
                    raise ProfileError("line %d: unknown key '%s'" % (index + 1, left))
                profile.aliases[code] = right
            elif section == "dpi":
                if left.lower() == "steps":
                    steps = [int(p) for p in right.split(",") if p.strip().isdigit()]
                    if steps:
                        profile.dpi_steps = steps
            elif section == "per-app":
                if left.lower() == "default":
                    profile.app_default = right.strip()
                else:
                    profile.app_rules.append((left.lower(), right.strip()))
        if not profile.name:
            raise ProfileError("the profile has no name")
        if not profile.vendor and not profile.product:
            raise ProfileError("the profile has no device")
        return profile

    def serialize(self):
        lines = ["# Key Remapper Ultra profile v1",
                 "profile = %s" % self.name,
                 "device = %04x:%04x" % (self.vendor, self.product)]
        if self.device_name:
            lines.append("device.name = %s" % self.device_name)
        lines.append("anti-lock = %s" % ("on" if self.anti_lock else "off"))
        lines.append("")
        if self.key_rules:
            lines.append("# key rules")
            for code in sorted(self.key_rules):
                parts = []
                for behavior in self.key_rules[code]:
                    if behavior["hold_ms"] is None:
                        parts.append("press:%s" % behavior["action"])
                    else:
                        parts.append("hold:%d:%s" % (behavior["hold_ms"], behavior["action"]))
                lines.append("%s = %s" % (key_name(code), " ; ".join(parts)))
            lines.append("")
        if self.combo_rules:
            lines.append("# combination rules")
            for rule in self.combo_rules:
                label = "+".join(key_name(code) for code in rule["keys"])
                if rule["hold_ms"] is None:
                    lines.append("%s = press:%s" % (label, rule["action"]))
                else:
                    lines.append("%s = hold:%d:%s" % (label, rule["hold_ms"], rule["action"]))
            lines.append("")
        if self.aliases:
            lines.append("[aliases]")
            for code in sorted(self.aliases):
                lines.append("%s = %s" % (key_name(code), self.aliases[code]))
            lines.append("")
        lines.append("[dpi]")
        lines.append("steps = %s" % ",".join(str(s) for s in self.dpi_steps))
        lines.append("")
        lines.append("[per-app]")
        for process, name in self.app_rules:
            lines.append("%s = %s" % (process, name))
        lines.append("default = %s" % self.app_default)
        lines.append("")
        return "\n".join(lines)

    def key_label(self, code):
        return self.aliases.get(code, key_name(code))
