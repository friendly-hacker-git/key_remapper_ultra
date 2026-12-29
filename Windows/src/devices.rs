// Made with Open Code (AI) for the world
//! Device discovery on Windows: the raw input device list gives every
//! keyboard and mouse of the session, the device interface path carries
//! the vendor/product ids (vid_1532&pid_022b) and HidD_GetProductString
//! the human readable name. Everything without administrator rights.

use std::ffi::c_void;

use crate::ffi::*;
use kru_core::keys::KeyCode;

/// Same shape as on Linux, so the profile store works unchanged.
#[derive(Debug, Clone)]
pub struct InputId {
    pub vendor: u16,
    pub product: u16,
}

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    /// The raw input device handle as string (used as stable id).
    pub path: String,
    pub name: String,
    pub id: InputId,
    /// All keys/buttons the device reports (for templates).
    pub keys: Vec<KeyCode>,
    /// True when the device also reports relative axes (a mouse).
    pub is_pointer: bool,
    /// True when the device reports absolute axes (joystick/pad).
    pub is_joystick: bool,
}

impl DeviceInfo {
    /// `vendor:product` in hex, the identity used by profiles.
    pub fn identity(&self) -> String {
        format!("{:04x}:{:04x}", self.id.vendor, self.id.product)
    }
}

fn from_wide(buffer: &[u16]) -> String {
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..len])
}

/// Parses vid/pid out of a device interface path like
/// `\\?\hid#vid_046d&pid_c52b&mi_00#...`.
fn vid_pid_of(interface: &str) -> Option<(u16, u16)> {
    let lower = interface.to_ascii_lowercase();
    let vid = lower.split("vid_").nth(1)?.get(0..4)?.parse::<u16>().ok()?;
    let pid = lower.split("pid_").nth(1)?.get(0..4)?.parse::<u16>().ok()?;
    Some((vid, pid))
}

/// Reads the product name of a HID device (falls back to a generic name).
unsafe fn product_name(interface: &[u16]) -> String {
    let handle = CreateFileW(
        interface.as_ptr(),
        0, // device query access, works without rights
        3, // FILE_SHARE_READ | FILE_SHARE_WRITE
        std::ptr::null(),
        3, // OPEN_EXISTING
        0,
        std::ptr::null_mut(),
    );
    if handle.is_null() || handle as usize == usize::MAX {
        return String::new();
    }
    let mut buffer = [0u16; 128];
    let ok = HidD_GetProductString(
        handle,
        buffer.as_mut_ptr() as *mut c_void,
        (buffer.len() * 2) as DWORD,
    );
    CloseHandle(handle);
    if ok == TRUE {
        let name = from_wide(&buffer);
        if !name.is_empty() {
            return name;
        }
    }
    String::new()
}

/// A keyboard key list for templates: every key the profile vocabulary
/// knows that also exists on Windows (full-size keyboard reference).
fn keyboard_key_list() -> Vec<KeyCode> {
    const NAMES: &[&str] = &[
        "esc", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "minus",
        "equal", "backspace", "tab", "q", "w", "e", "r", "t", "y", "u", "i",
        "o", "p", "leftbrace", "rightbrace", "enter", "leftctrl", "a", "s",
        "d", "f", "g", "h", "j", "k", "l", "semicolon", "apostrophe", "grave",
        "leftshift", "backslash", "z", "x", "c", "v", "b", "n", "m", "comma",
        "dot", "slash", "rightshift", "kpasterisk", "leftalt", "space",
        "capslock", "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9",
        "f10", "numlock", "scrolllock", "kp7", "kp8", "kp9", "kpminus", "kp4",
        "kp5", "kp6", "kpplus", "kp1", "kp2", "kp3", "kp0", "kpdot", "f11",
        "f12", "kpslash", "kpenter", "rightctrl", "rightalt", "home", "up",
        "pageup", "left", "right", "end", "down", "pagedown", "insert",
        "delete", "leftmeta", "rightmeta", "compose", "mute", "volumedown",
        "volumeup", "sysrq", "pause",
    ];
    NAMES.iter().filter_map(|n| kru_core::keys::key_code(n)).collect()
}

/// Mouse button list for templates.
fn mouse_key_list() -> Vec<KeyCode> {
    const NAMES: &[&str] = &["btn_left", "btn_right", "btn_middle",
        "btn_side", "btn_extra"];
    NAMES.iter().filter_map(|n| kru_core::keys::key_code(n)).collect()
}

/// Enumerates all keyboards and mice of this session.
pub unsafe fn scan() -> Vec<DeviceInfo> {
    let mut count: UINT = 0;
    GetRawInputDeviceList(std::ptr::null_mut(), &mut count,
                          std::mem::size_of::<RAWINPUTDEVICELIST>() as UINT);
    if count == 0 {
        return Vec::new();
    }
    let mut list = vec![
        RAWINPUTDEVICELIST {
            hDevice: std::ptr::null_mut(),
            dwType: 0,
        };
        count as usize
    ];
    let got = GetRawInputDeviceList(
        list.as_mut_ptr(),
        &mut count,
        std::mem::size_of::<RAWINPUTDEVICELIST>() as UINT,
    );
    if got == 0 || got == u32::MAX {
        return Vec::new();
    }
    let mut devices = Vec::new();
    for entry in list.iter().take(got as usize) {
        // Only keyboards and mice - other HID devices are not remapped.
        let is_keyboard = entry.dwType == RIM_TYPEKEYBOARD;
        let is_mouse = entry.dwType == RIM_TYPEMOUSE;
        let is_hid = entry.dwType == RIM_TYPEHID;
        if !is_keyboard && !is_mouse && !is_hid {
            continue;
        }

        // Device interface path (the stable id, contains vid/pid).
        let mut size: UINT = 0;
        GetRawInputDeviceInfoW(entry.hDevice, RIDI_DEVICENAME,
                               std::ptr::null_mut(), &mut size);
        if size == 0 {
            continue;
        }
        let mut buffer = vec![0u16; size as usize + 1];
        if GetRawInputDeviceInfoW(entry.hDevice, RIDI_DEVICENAME,
                                  buffer.as_mut_ptr() as *mut c_void,
                                  &mut size) == 0 || size == 0 {
            continue;
        }
        let interface = from_wide(&buffer);
        let (vendor, product) = vid_pid_of(&interface)
            .unwrap_or((0, 0));

        // Product name via HID (a friendly name or a generic fallback).
        let mut name = product_name(&buffer);
        if name.is_empty() {
            name = if is_keyboard {
                format!("Keyboard {:04x}:{:04x}", vendor, product)
            } else if is_mouse {
                format!("Mouse {:04x}:{:04x}", vendor, product)
            } else {
                continue; // unknown HID collection without ids - skip
            };
        }

        devices.push(DeviceInfo {
            path: interface,
            name,
            id: InputId { vendor, product },
            keys: if is_keyboard { keyboard_key_list() }
                  else { mouse_key_list() },
            is_pointer: is_mouse,
            is_joystick: false,
        });
    }
    devices
}
