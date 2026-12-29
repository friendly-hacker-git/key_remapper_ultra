// Made with Open Code (AI) for the world
//! Key codes and names - the vocabulary of the profiles.
//!
//! Profiles use the Linux input event names in their short form:
//! `a`, `leftctrl`, `f5`, `btn_left`, `btn_trigger`, `abs_x` (axes).
//! Every name can also be written as the raw numeric code (`key_30`)
//! so unknown or exotic keys still work. Names are case insensitive.

use std::collections::HashMap;

/// A key or button of an input device (Linux event code).
pub type KeyCode = u16;

/// An axis of an input device (Linux ABS code).
pub type AxisCode = u16;

/// Well known keys and buttons (short name -> Linux event code).
/// Generated from the kernel's input-event-codes.h layout.
pub const KEY_TABLE: &[(&str, KeyCode)] = &[
    // Escape row
    ("esc", 1), ("1", 2), ("2", 3), ("3", 4), ("4", 5), ("5", 6),
    ("6", 7), ("7", 8), ("8", 9), ("9", 10), ("0", 11),
    ("minus", 12), ("equal", 13), ("backspace", 14),
    // Number row
    ("tab", 15), ("q", 16), ("w", 17), ("e", 18), ("r", 19), ("t", 20),
    ("y", 21), ("u", 22), ("i", 23), ("o", 24), ("p", 25),
    ("leftbrace", 26), ("rightbrace", 27), ("enter", 28),
    ("leftctrl", 29),
    // Upper letter row
    ("a", 30), ("s", 31), ("d", 32), ("f", 33), ("g", 34), ("h", 35),
    ("j", 36), ("k", 37), ("l", 38), ("semicolon", 39), ("apostrophe", 40),
    ("grave", 41), ("leftshift", 42), ("backslash", 43),
    // Lower letter row
    ("z", 44), ("x", 45), ("c", 46), ("v", 47), ("b", 48), ("n", 49),
    ("m", 50), ("comma", 51), ("dot", 52), ("slash", 53),
    ("rightshift", 54), ("kpasterisk", 55), ("leftalt", 56),
    // Middle block
    ("space", 57), ("capslock", 58),
    ("f1", 59), ("f2", 60), ("f3", 61), ("f4", 62), ("f5", 63),
    ("f6", 64), ("f7", 65), ("f8", 66), ("f9", 67), ("f10", 68),
    ("numlock", 69), ("scrolllock", 70),
    // Keypad
    ("kp7", 71), ("kp8", 72), ("kp9", 73), ("kpminus", 74),
    ("kp4", 75), ("kp5", 76), ("kp6", 77), ("kpplus", 78),
    ("kp1", 79), ("kp2", 80), ("kp3", 81), ("kp0", 82), ("kpdot", 83),
    ("zenkakuhankaku", 85),
    // Right block of a 102/105 key keyboard
    ("102nd", 86), ("f11", 87), ("f12", 88), ("ro", 89), ("katakana", 90),
    ("hiragana", 91), ("henkan", 92), ("katakana_hiragana", 93), ("muhenkan", 94),
    ("kpjpcomma", 95), ("kpenter", 96), ("rightctrl", 97), ("kpslash", 98),
    ("sysrq", 99), ("rightalt", 100), ("linefeed", 101),
    // Navigation block
    ("home", 102), ("up", 103), ("pageup", 104), ("left", 105),
    ("right", 106), ("end", 107), ("down", 108), ("pageup2", 104),
    ("pagedown", 109), ("insert", 110), ("delete", 111),
    // Multimedia / extra
    ("mute", 113), ("volumedown", 114), ("volumeup", 115),
    ("power", 116), ("kpequal", 117), ("kpplusminus", 118), ("pause", 119),
    ("scale", 120), ("kpcomma", 121), ("hangeul", 122), ("hanja", 123),
    ("yen", 124), ("leftmeta", 125), ("rightmeta", 126), ("compose", 127),
    ("stop", 128), ("again", 129), ("props", 130), ("undo", 131),
    ("front", 132), ("copy", 133), ("open", 134), ("paste", 135),
    ("find", 136), ("cut", 137), ("help", 138), ("menu", 139),
    ("calc", 140), ("setup", 141), ("sleep", 142), ("wakeup", 143),
    ("file", 144), ("sendfile", 145), ("deletefile", 146), ("xfer", 147),
    ("prog1", 148), ("prog2", 149), ("www", 150), ("msdos", 151),
    ("coffee", 152), ("direction", 153), ("cyclewindows", 154),
    ("mail", 155), ("bookmarks", 156), ("computer", 157), ("back", 158),
    ("forward", 159), ("closecd", 160), ("ejectcd", 161), ("ejectclosecd", 162),
    ("nextsong", 163), ("playpause", 164), ("previoussong", 165),
    ("stopcd", 166), ("record", 167), ("rewind", 168), ("phone", 169),
    ("iso", 170), ("config", 171), ("homepage", 172), ("refresh", 173),
    ("exit", 174), ("move", 175), ("edit", 176), ("scrollup", 177),
    ("scrolldown", 178), ("kpleftparen", 179), ("kprightparen", 180),
    ("new", 181), ("redo", 182),
    ("f13", 183), ("f14", 184), ("f15", 185), ("f16", 186), ("f17", 187),
    ("f18", 188), ("f19", 189), ("f20", 190), ("f21", 191), ("f22", 192),
    ("f23", 193), ("f24", 194),
    ("playcd", 200), ("pausecd", 201), ("prog3", 202), ("prog4", 203),
    ("dashboard", 204), ("suspend", 205), ("close", 206), ("play", 207),
    ("fastforward", 208), ("bounce", 209), ("print", 210), ("help2", 211),
    ("calendar", 212), ("channeldown", 217), ("channelup", 218),
    ("break", 219), ("unknown220", 220), ("unknown221", 221),
    ("pc", 222), ("lights", 223),
    // Pointer buttons
    ("btn_0", 256), ("btn_1", 257), ("btn_2", 258), ("btn_3", 259),
    ("btn_4", 260), ("btn_5", 261), ("btn_6", 262), ("btn_7", 263),
    ("btn_8", 264), ("btn_9", 265),
    ("btn_left", 272), ("btn_right", 273), ("btn_middle", 274),
    ("btn_side", 275), ("btn_extra", 276), ("btn_forward", 277),
    ("btn_back", 278), ("btn_task", 279),
    ("btn_trigger", 288), ("btn_thumb", 289), ("btn_thumb2", 290),
    ("btn_top", 291), ("btn_top2", 292), ("btn_pinkie", 293),
    ("btn_base", 294), ("btn_base2", 295), ("btn_base3", 296),
    ("btn_base4", 297), ("btn_base5", 298), ("btn_base6", 299),
    ("btn_dead", 303),
    // Gamepad
    ("btn_south", 304), ("btn_a", 304), ("btn_east", 305), ("btn_b", 305),
    ("btn_c", 306), ("btn_north", 307), ("btn_x", 307), ("btn_west", 308),
    ("btn_y", 308), ("btn_z", 309), ("btn_tl", 310), ("btn_tr", 311),
    ("btn_tl2", 312), ("btn_tr2", 313), ("btn_select", 314),
    ("btn_start", 315), ("btn_mode", 316), ("btn_thumbl", 317),
    ("btn_thumbr", 318),
    ("btn_dpad_up", 544), ("btn_dpad_down", 545), ("btn_dpad_left", 546),
    ("btn_dpad_right", 547),
    //misc
    ("btn_tool_pen", 320), ("btn_tool_rubber", 321), ("btn_tool_brush", 322),
    ("btn_tool_pencil", 323), ("btn_tool_airbrush", 324), ("btn_tool_finger", 325),
    ("btn_tool_mouse", 326), ("btn_touch", 327), ("btn_stylus", 330),
    ("btn_stylus2", 331), ("btn_tool_doubletap", 333), ("btn_tool_tripletap", 334),
    ("btn_tool_quadtap", 335),
];

/// Well known axes.
pub const AXIS_TABLE: &[(&str, AxisCode)] = &[
    ("abs_x", 0), ("abs_y", 1), ("abs_z", 2), ("abs_rx", 3), ("abs_ry", 4),
    ("abs_rz", 5), ("abs_throttle", 6), ("abs_rudder", 7),
    ("abs_wheel", 8), ("abs_gas", 9), ("abs_brake", 10),
    ("abs_hat0x", 16), ("abs_hat0y", 17), ("abs_hat1x", 18), ("abs_hat1y", 19),
    ("abs_hat2x", 20), ("abs_hat2y", 21), ("abs_hat3x", 22), ("abs_hat3y", 23),
    ("abs_pressure", 24), ("abs_distance", 25),
    ("abs_tilt_x", 26), ("abs_tilt_y", 27), ("abs_tool_width", 28),
    ("abs_volume", 32), ("abs_misc", 40),
    ("abs_mt_slot", 47), ("abs_mt_touch_major", 48), ("abs_mt_width_major", 50),
    ("abs_mt_position_x", 53), ("abs_mt_position_y", 54),
    ("abs_mt_tracking_id", 57),
];

fn normalize(name: &str) -> String {
    let mut text = name.trim().to_ascii_lowercase();
    // The "key_" prefix from the raw kernel names is optional and is
    // always accepted ("key_a" = "a", "key_42" = 42).
    if let Some(rest) = text.strip_prefix("key_") {
        text = rest.to_string();
    }
    text
}

/// Turns a profile name into a Linux key code. Accepts the short name
/// (`a`, `btn_left`), the kernel name (`KEY_A`) and raw numbers
/// (`key_30`, `30`).
pub fn key_code(name: &str) -> Option<KeyCode> {
    let text = normalize(name);
    if text.chars().all(|c| c.is_ascii_digit()) && !text.is_empty() {
        return text.parse::<KeyCode>().ok();
    }
    for (known, code) in KEY_TABLE {
        if *known == text {
            return Some(*code);
        }
    }
    None
}

/// The canonical short name of a key code (for writing profiles and
/// for the display). Raw numbers become `key_<code>`.
pub fn key_name(code: KeyCode) -> String {
    for (known, known_code) in KEY_TABLE {
        if *known_code == code {
            // Prefer the non-alias entry: aliases would shadow the
            // primary name of a code.
            return known.to_string();
        }
    }
    format!("key_{}", code)
}

/// Turns a profile name into an axis code.
pub fn axis_code(name: &str) -> Option<AxisCode> {
    let text = normalize(name);
    if text.chars().all(|c| c.is_ascii_digit()) && !text.is_empty() {
        return text.parse::<AxisCode>().ok();
    }
    for (known, code) in AXIS_TABLE {
        if *known == text {
            return Some(*code);
        }
    }
    None
}

/// The canonical short name of an axis code.
pub fn axis_name(code: AxisCode) -> String {
    for (known, known_code) in AXIS_TABLE {
        if *known_code == code {
            return known.to_string();
        }
    }
    format!("abs_{}", code)
}

/// The whole table as a map, used by the template generator.
pub fn key_lookup() -> HashMap<&'static str, KeyCode> {
    KEY_TABLE.iter().copied().collect()
}

/// Names a set of keys - for combo display and notifications.
pub fn combo_label(keys: &[KeyCode]) -> String {
    keys.iter()
        .map(|k| key_name(*k))
        .collect::<Vec<_>>()
        .join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_codes() {
        assert_eq!(key_code("a"), Some(30));
        assert_eq!(key_code("KEY_A"), Some(30));
        assert_eq!(key_code("key_a"), Some(30));
        assert_eq!(key_code("leftctrl"), Some(29));
        assert_eq!(key_code("btn_left"), Some(272));
        assert_eq!(key_code("btn_south"), Some(304));
        assert_eq!(key_code("f24"), Some(194));
        assert_eq!(key_code("42"), Some(42));
        assert_eq!(key_code("key_42"), Some(42));
        assert_eq!(key_code("no-such-key"), None);
    }

    #[test]
    fn canonical_names() {
        assert_eq!(key_name(30), "a");
        assert_eq!(key_name(272), "btn_left");
        // 306 has two entries (btn_c) - the primary must be returned.
        assert_eq!(key_name(306), "btn_c");
        assert_eq!(key_name(6000), "key_6000");
    }

    #[test]
    fn axes() {
        assert_eq!(axis_code("abs_x"), Some(0));
        assert_eq!(axis_code("ABS_RX"), Some(3));
        assert_eq!(axis_name(0), "abs_x");
        assert_eq!(axis_code("abs_hat0x"), Some(16));
    }

    #[test]
    fn labels() {
        assert_eq!(combo_label(&[29, 34]), "leftctrl+g");
    }
}
