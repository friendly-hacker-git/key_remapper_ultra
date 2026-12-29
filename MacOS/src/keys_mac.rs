// Made with Open Code (AI) for the world
//! Profile key names <-> macOS virtual key codes (HIToolbox layout).
//! The engine keeps working with the shared profile vocabulary, this
//! table translates at the system border - profiles written on Linux
//! or Windows work here unchanged.

use kru_core::keys::{self, KeyCode};

/// Profile key name -> macOS virtual key code.
pub fn mac_keycode(name: &str) -> Option<u8> {
    let code: u8 = match name {
        "a" => 0, "s" => 1, "d" => 2, "f" => 3, "h" => 4, "g" => 5,
        "z" => 6, "x" => 7, "c" => 8, "v" => 9, "b" => 11,
        "q" => 12, "w" => 13, "e" => 14, "r" => 15, "y" => 16, "t" => 17,
        "1" => 18, "2" => 19, "3" => 20, "4" => 21, "6" => 22, "5" => 23,
        "equal" => 24, "9" => 25, "7" => 26, "minus" => 27, "8" => 28,
        "0" => 29, "rightbrace" => 30, "o" => 31, "u" => 32,
        "leftbrace" => 33, "i" => 34, "p" => 35, "enter" => 36,
        "l" => 37, "j" => 38, "apostrophe" => 39, "k" => 40,
        "semicolon" => 41, "backslash" => 42, "comma" => 43,
        "slash" => 44, "n" => 45, "m" => 46, "dot" => 47, "grave" => 50,
        "kpdot" => 65, "kpasterisk" => 67, "kpplus" => 69,
        "numlock" => 71, "kpslash" => 75, "kpenter" => 76,
        "kpminus" => 78, "leftmeta" => 55, "leftshift" => 56,
        "capslock" => 57, "leftalt" => 58, "leftctrl" => 59,
        "rightshift" => 60, "rightalt" => 61, "rightctrl" => 62,
        "space" => 49, "tab" => 48, "backspace" => 51, "esc" => 53,
        "f1" => 122, "f2" => 120, "f3" => 99, "f4" => 118, "f5" => 96,
        "f6" => 97, "f7" => 98, "f8" => 100, "f9" => 101, "f10" => 109,
        "f11" => 103, "f12" => 111,
        "home" => 115, "pageup" => 116, "delete" => 117, "end" => 119,
        "pagedown" => 121, "left" => 123, "right" => 124, "down" => 125,
        "up" => 126, "help" => 114,
        "mute" => 71, "volumedown" => 73, "volumeup" => 72,
        "kp0" => 82, "kp1" => 83, "kp2" => 84, "kp3" => 85, "kp4" => 86,
        "kp5" => 87, "kp6" => 88, "kp7" => 89, "kp8" => 91, "kp9" => 92,
        "kpequal" => 81,
        _ => return None,
    };
    Some(code)
}

/// macOS virtual key code -> profile key code.
pub fn mac_to_key(virtual_key: u8) -> Option<KeyCode> {
    const TABLE: &[(u8, &str)] = &[
        (0, "a"), (1, "s"), (2, "d"), (3, "f"), (4, "h"), (5, "g"),
        (6, "z"), (7, "x"), (8, "c"), (9, "v"), (11, "b"),
        (12, "q"), (13, "w"), (14, "e"), (15, "r"), (16, "y"), (17, "t"),
        (18, "1"), (19, "2"), (20, "3"), (21, "4"), (22, "6"), (23, "5"),
        (24, "equal"), (25, "9"), (26, "7"), (27, "minus"), (28, "8"),
        (29, "0"), (30, "rightbrace"), (31, "o"), (32, "u"),
        (33, "leftbrace"), (34, "i"), (35, "p"), (36, "enter"),
        (37, "l"), (38, "j"), (39, "apostrophe"), (40, "k"),
        (41, "semicolon"), (42, "backslash"), (43, "comma"), (44, "slash"),
        (45, "n"), (46, "m"), (47, "dot"), (50, "grave"),
        (65, "kpdot"), (67, "kpasterisk"), (69, "kpplus"), (71, "mute"),
        (73, "volumedown"), (72, "volumeup"),
        (75, "kpslash"), (76, "kpenter"), (78, "kpminus"),
        (55, "leftmeta"), (56, "leftshift"), (57, "capslock"),
        (58, "leftalt"), (59, "leftctrl"), (60, "rightshift"),
        (61, "rightalt"), (62, "rightctrl"),
        (49, "space"), (48, "tab"), (51, "backspace"), (53, "esc"),
        (122, "f1"), (120, "f2"), (99, "f3"), (118, "f4"), (96, "f5"),
        (97, "f6"), (98, "f7"), (100, "f8"), (101, "f9"), (109, "f10"),
        (103, "f11"), (111, "f12"),
        (115, "home"), (116, "pageup"), (117, "delete"), (119, "end"),
        (121, "pagedown"), (123, "left"), (124, "right"), (125, "down"),
        (126, "up"), (114, "help"),
        (81, "kpequal"),
        (82, "kp0"), (83, "kp1"), (84, "kp2"), (85, "kp3"), (86, "kp4"),
        (87, "kp5"), (88, "kp6"), (89, "kp7"), (91, "kp8"), (92, "kp9"),
    ];
    for (code, name) in TABLE {
        if *code == virtual_key {
            return keys::key_code(name);
        }
    }
    None
}

/// Modifier keys arrive as FlagsChanged events (no key codes in the
/// usual sense) - handled through the flags state in events.rs.
pub fn is_modifier(virtual_key: u8) -> bool {
    matches!(virtual_key,
        55 | 56 | 57 | 58 | 59 | 60 | 61 | 62 | 63)
}

/// Mouse buttons -> profile key codes.
pub fn button_to_key(button: i64) -> Option<KeyCode> {
    let name = match button {
        0 => "btn_left",
        1 => "btn_right",
        2 => "btn_middle",
        3 => "btn_side",
        4 => "btn_extra",
        _ => return None,
    };
    keys::key_code(name)
}
