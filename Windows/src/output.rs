// Made with Open Code (AI) for the world
//! Sending input on Windows: SendInput with scan codes (layout
//! independent, same key table as the profiles) plus unicode for text.
//! No administrator rights are needed for any of this.

use crate::ffi::*;
use kru_core::keys::{self, KeyCode};
use kru_core::action::{ScrollDir, JoyDir};

/// Maps a profile key code to the pair (set-1 scan code, extended flag).
/// Extended keys (right Alt/Ctrl, arrows, ...) use the E0 prefix.
fn key_to_scan(code: KeyCode) -> Option<(u16, bool)> {
    let name = keys::key_name(code);
    let name = name.as_str();
    let (scan, ext): (u16, bool) = match name {
        "esc" => (0x01, false),
        "1" => (0x02, false),
        "2" => (0x03, false),
        "3" => (0x04, false),
        "4" => (0x05, false),
        "5" => (0x06, false),
        "6" => (0x07, false),
        "7" => (0x08, false),
        "8" => (0x09, false),
        "9" => (0x0A, false),
        "0" => (0x0B, false),
        "minus" => (0x0C, false),
        "equal" => (0x0D, false),
        "backspace" => (0x0E, false),
        "tab" => (0x0F, false),
        "q" => (0x10, false),
        "w" => (0x11, false),
        "e" => (0x12, false),
        "r" => (0x13, false),
        "t" => (0x14, false),
        "y" => (0x15, false),
        "u" => (0x16, false),
        "i" => (0x17, false),
        "o" => (0x18, false),
        "p" => (0x19, false),
        "leftbrace" => (0x1A, false),
        "rightbrace" => (0x1B, false),
        "enter" => (0x1C, false),
        "leftctrl" => (0x1D, false),
        "a" => (0x1E, false),
        "s" => (0x1F, false),
        "d" => (0x20, false),
        "f" => (0x21, false),
        "g" => (0x22, false),
        "h" => (0x23, false),
        "j" => (0x24, false),
        "k" => (0x25, false),
        "l" => (0x26, false),
        "semicolon" => (0x27, false),
        "apostrophe" => (0x28, false),
        "grave" => (0x29, false),
        "leftshift" => (0x2A, false),
        "backslash" => (0x2B, false),
        "z" => (0x2C, false),
        "x" => (0x2D, false),
        "c" => (0x2E, false),
        "v" => (0x2F, false),
        "b" => (0x30, false),
        "n" => (0x31, false),
        "m" => (0x32, false),
        "comma" => (0x33, false),
        "dot" => (0x34, false),
        "slash" => (0x35, false),
        "rightshift" => (0x36, false),
        "kpasterisk" => (0x37, false),
        "leftalt" => (0x38, false),
        "space" => (0x39, false),
        "capslock" => (0x3A, false),
        "f1" => (0x3B, false),
        "f2" => (0x3C, false),
        "f3" => (0x3D, false),
        "f4" => (0x3E, false),
        "f5" => (0x3F, false),
        "f6" => (0x40, false),
        "f7" => (0x41, false),
        "f8" => (0x42, false),
        "f9" => (0x43, false),
        "f10" => (0x44, false),
        "numlock" => (0x45, false),
        "scrolllock" => (0x46, false),
        "kp7" => (0x47, false),
        "kp8" => (0x48, false),
        "kp9" => (0x49, false),
        "kpminus" => (0x4A, false),
        "kp4" => (0x4B, false),
        "kp5" => (0x4C, false),
        "kp6" => (0x4D, false),
        "kpplus" => (0x4E, false),
        "kp1" => (0x4F, false),
        "kp2" => (0x50, false),
        "kp3" => (0x51, false),
        "kpdot" => (0x53, false),
        "sysrq" => (0x37, true),
        "rightalt" => (0x38, true),
        "kpenter" => (0x1C, true),
        "rightctrl" => (0x1D, true),
        "kp0" => (0x52, false),
        "kpslash" => (0x35, true),
        "rightmeta" => (0x5C, true),
        "compose" => (0x5D, true),
        "f11" => (0x57, false),
        "f12" => (0x58, false),
        "home" => (0x47, true),
        "up" => (0x48, true),
        "pageup" => (0x49, true),
        "left" => (0x4B, true),
        "right" => (0x4D, true),
        "end" => (0x4F, true),
        "down" => (0x50, true),
        "pagedown" => (0x51, true),
        "insert" => (0x52, true),
        "delete" => (0x53, true),
        "leftmeta" => (0x5B, true),
        "mute" => (0xAD, false),
        "volumedown" => (0xAE, false),
        "volumeup" => (0xAF, false),
        "pause" => (0x45, true),
        "power" => (0x5E, false),
        "sleep" => (0x5F, false),
        "wakeup" => (0xE3, false),
        "stop" => (0xB2, false),
        "again" => (0xB3, false),
        "props" => (0xB4, false),
        "undo" => (0xB5, false),
        "front" => (0xB6, false),
        "copy" => (0xB7, false),
        "open" => (0xB8, false),
        "paste" => (0xB9, false),
        "find" => (0xBA, false),
        "cut" => (0xBC, false),
        "help" => (0xBD, false),
        "menu" => (0xE5, true),
        "calc" => (0xE1, false),
        _ => return None,
    };
    Some((scan, ext))
}

/// Reverse table: scan code (with E0 flag) -> profile key code.
pub fn scan_to_key(scan: u16, extended: bool) -> Option<KeyCode> {
    const EXT: u16 = 0x100;
    let combined = scan | if extended { EXT } else { 0 };
    let name: &str = match combined {
        0x01 => "esc",
        0x02 => "1",
        0x03 => "2",
        0x04 => "3",
        0x05 => "4",
        0x06 => "5",
        0x07 => "6",
        0x08 => "7",
        0x09 => "8",
        0x0A => "9",
        0x0B => "0",
        0x0C => "minus",
        0x0D => "equal",
        0x0E => "backspace",
        0x0F => "tab",
        0x10 => "q",
        0x11 => "w",
        0x12 => "e",
        0x13 => "r",
        0x14 => "t",
        0x15 => "y",
        0x16 => "u",
        0x17 => "i",
        0x18 => "o",
        0x19 => "p",
        0x1A => "leftbrace",
        0x1B => "rightbrace",
        0x1C => "enter",
        0x1D => "leftctrl",
        0x1E => "a",
        0x1F => "s",
        0x20 => "d",
        0x21 => "f",
        0x22 => "g",
        0x23 => "h",
        0x24 => "j",
        0x25 => "k",
        0x26 => "l",
        0x27 => "semicolon",
        0x28 => "apostrophe",
        0x29 => "grave",
        0x2A => "leftshift",
        0x2B => "backslash",
        0x2C => "z",
        0x2D => "x",
        0x2E => "c",
        0x2F => "v",
        0x30 => "b",
        0x31 => "n",
        0x32 => "m",
        0x33 => "comma",
        0x34 => "dot",
        0x35 => "slash",
        0x36 => "rightshift",
        0x37 => "kpasterisk",
        0x38 => "leftalt",
        0x39 => "space",
        0x3A => "capslock",
        0x3B => "f1",
        0x3C => "f2",
        0x3D => "f3",
        0x3E => "f4",
        0x3F => "f5",
        0x40 => "f6",
        0x41 => "f7",
        0x42 => "f8",
        0x43 => "f9",
        0x44 => "f10",
        0x45 => "numlock",
        0x46 => "scrolllock",
        0x47 => "kp7",
        0x48 => "kp8",
        0x49 => "kp9",
        0x4A => "kpminus",
        0x4B => "kp4",
        0x4C => "kp5",
        0x4D => "kp6",
        0x4E => "kpplus",
        0x4F => "kp1",
        0x50 => "kp2",
        0x51 => "kp3",
        0x52 => "kp0",
        0x53 => "kpdot",
        0x57 => "f11",
        0x58 => "f12",
        0xAD => "mute",
        0xAE => "volumedown",
        0xAF => "volumeup",
        0x137 => "sysrq",
        0x0138 => "rightalt",
        0x011C => "kpenter",
        0x011D => "rightctrl",
        0x0135 => "kpslash",
        0x0147 => "home",
        0x0148 => "up",
        0x0149 => "pageup",
        0x014B => "left",
        0x014D => "right",
        0x014F => "end",
        0x0150 => "down",
        0x0151 => "pagedown",
        0x0152 => "insert",
        0x0153 => "delete",
        0x015B => "leftmeta",
        0x015C => "rightmeta",
        0x015D => "compose",
        0x0145 => "pause",
        0x01E5 => "menu",
        0xE1 => "calc",
        0x5E => "power",
        0x5F => "sleep",
        0xE3 => "wakeup",
        0xB2 => "stop",
        0xB3 => "again",
        0xB4 => "props",
        0xB5 => "undo",
        0xB6 => "front",
        0xB7 => "copy",
        0xB8 => "open",
        0xB9 => "paste",
        0xBA => "find",
        0xBC => "cut",
        0xBD => "help",
        _ => return None,
    };
    keys::key_code(name)
}

unsafe fn send(inputs: &[INPUT]) {
    if !inputs.is_empty() {
        SendInput(inputs.len() as UINT, inputs.as_ptr(),
                  std::mem::size_of::<INPUT>() as i32);
    }
}

fn key_input(scan: u16, extended: bool, up: bool) -> INPUT {
    let mut flags = KEYEVENTF_SCANCODE;
    if extended {
        flags |= 0x0004; // KEYEVENTF_EXTENDEDKEY
    }
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        union: INPUTUNION {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Press or release one key of the profile vocabulary.
pub fn key(code: KeyCode, pressed: bool) -> bool {
    if let Some((scan, ext)) = key_to_scan(code) {
        unsafe { send(&[key_input(scan, ext, !pressed)]) };
        true
    } else {
        false
    }
}

/// Types text via unicode events (works with every keyboard layout).
pub fn text(value: &str) {
    let mut inputs = Vec::new();
    let units: Vec<u16> = value.encode_utf16().collect();
    for unit in units {
        for up in [false, true] {
            let mut flags = KEYEVENTF_UNICODE;
            if up {
                flags |= KEYEVENTF_KEYUP;
            }
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                union: INPUTUNION {
                    ki: KEYBDINPUT {
                        wVk: 0,
                        wScan: unit,
                        dwFlags: flags,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
        }
    }
    unsafe { send(&inputs) };
}

/// One mouse wheel step.
pub fn wheel(dir: ScrollDir) {
    use kru_core::action::ScrollDir::*;
    if dir == ScrollDir::Click {
        // A wheel click is the middle button.
        for pressed in [true, false] {
            let flags = if pressed { MOUSEEVENTF_MIDDLEDOWN }
                        else { MOUSEEVENTF_MIDDLEUP };
            unsafe {
                send(&[INPUT {
                    r#type: INPUT_MOUSE,
                    union: INPUTUNION {
                        mi: MOUSEINPUT {
                            dx: 0, dy: 0, mouseData: 0,
                            dwFlags: flags, time: 0, dwExtraInfo: 0,
                        },
                    },
                }]);
            }
        }
        return;
    }
    let (flags, amount) = match dir {
        Up => (MOUSEEVENTF_WHEEL, WHEEL_DELTA as i32),
        Down => (MOUSEEVENTF_WHEEL, -(WHEEL_DELTA as i32)),
        Left => (MOUSEEVENTF_HWHEEL, -(WHEEL_DELTA as i32)),
        Right => (MOUSEEVENTF_HWHEEL, WHEEL_DELTA as i32),
        Click => return,
    };
    unsafe {
        send(&[INPUT {
            r#type: INPUT_MOUSE,
            union: INPUTUNION {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: amount as DWORD,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }]);
    }
}

/// Scaled relative mouse movement (pointer speed / "DPI" profile rules).
pub fn move_relative(dx: i32, dy: i32) {
    unsafe {
        send(&[INPUT {
            r#type: INPUT_MOUSE,
            union: INPUTUNION {
                mi: MOUSEINPUT {
                    dx,
                    dy,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_MOVE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }]);
    }
}

/// Extra mouse buttons (side keys) - used by button rules.
pub fn xbutton(number: u16, pressed: bool) {
    let flags = if pressed { MOUSEEVENTF_XDOWN } else { MOUSEEVENTF_XUP };
    unsafe {
        send(&[INPUT {
            r#type: INPUT_MOUSE,
            union: INPUTUNION {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: number as DWORD,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }]);
    }
}

/// Joystick axes need a virtual driver on Windows (vJoy/ViGEm). This
/// build reports the limitation once instead of pretending.
pub fn joystick_unsupported(_dir: JoyDir) {}
