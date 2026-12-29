// Made with Open Code (AI) for the world
//! Device discovery on macOS: IOHIDManager lists the keyboards and
//! mice of the session with vendor/product ids and product names -
//! the same DeviceInfo shape as the other ports, so the profile
//! store and the tray menus work unchanged.

use crate::ffi::*;
use std::os::raw::c_void;
use std::os::raw::c_char;
use kru_core::keys::KeyCode;

#[derive(Debug, Clone)]
pub struct InputId {
    pub vendor: u16,
    pub product: u16,
}

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    /// The IOHIDDevice pointer as hex string (stable for this login).
    pub path: String,
    pub name: String,
    pub id: InputId,
    pub keys: Vec<KeyCode>,
    pub is_pointer: bool,
    pub is_joystick: bool,
}

impl DeviceInfo {
    pub fn identity(&self) -> String {
        format!("{:04x}:{:04x}", self.id.vendor, self.id.product)
    }
}

unsafe fn cf_number_u16(value: *const c_void) -> u16 {
    if value.is_null() {
        return 0;
    }
    // CFNumber: read as 32 bit integer (works for every number size).
    let get = sel("intValue");
    let number: i64 = {
        let result = objc_msgSend(value as id, get) as isize;
        result as i64
    };
    number as u16
}

unsafe fn cf_string_value(value: *const c_void) -> String {
    if value.is_null() {
        return String::new();
    }
    // UTF8String -> C string
    let utf8 = objc_msgSend(value as id, sel("UTF8String")) as *const c_char;
    if utf8.is_null() {
        return String::new();
    }
    let mut bytes = Vec::new();
    let mut pointer = utf8;
    loop {
        let byte = *pointer as u8;
        if byte == 0 {
            break;
        }
        bytes.push(byte);
        pointer = pointer.add(1);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn keyboard_key_list() -> Vec<KeyCode> {
    const NAMES: &[&str] = &[
        "esc", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "minus",
        "equal", "backspace", "tab", "q", "w", "e", "r", "t", "y", "u",
        "i", "o", "p", "leftbrace", "rightbrace", "enter", "leftctrl",
        "a", "s", "d", "f", "g", "h", "j", "k", "l", "semicolon",
        "apostrophe", "grave", "leftshift", "backslash", "z", "x", "c",
        "v", "b", "n", "m", "comma", "dot", "slash", "rightshift",
        "kpasterisk", "leftalt", "space", "capslock", "f1", "f2", "f3",
        "f4", "f5", "f6", "f7", "f8", "f9", "f10", "numlock", "kp7",
        "kp8", "kp9", "kpminus", "kp4", "kp5", "kp6", "kpplus", "kp1",
        "kp2", "kp3", "kp0", "kpdot", "kpequal", "kpslash", "kpenter",
        "rightctrl", "rightalt", "home", "up", "pageup", "left", "right",
        "end", "down", "pagedown", "help", "delete", "leftmeta",
        "mute", "volumedown", "volumeup",
    ];
    NAMES.iter().filter_map(|n| kru_core::keys::key_code(n)).collect()
}

fn mouse_key_list() -> Vec<KeyCode> {
    const NAMES: &[&str] = &["btn_left", "btn_right", "btn_middle",
        "btn_side", "btn_extra"];
    NAMES.iter().filter_map(|n| kru_core::keys::key_code(n)).collect()
}

/// Enumerates keyboards and mice via IOHIDManager.
pub unsafe fn scan() -> Vec<DeviceInfo> {
    let manager = IOHIDManagerCreate(std::ptr::null(), kIOHIDOptionsTypeNone);
    if manager.is_null() {
        return Vec::new();
    }
    // Open without filters: read-only access is enough for discovery.
    if IOHIDManagerOpen(manager, kIOHIDOptionsTypeNone) != 0 {
        return Vec::new();
    }
    let devices = IOHIDManagerCopyDevices(manager);
    let mut found = Vec::new();
    if !devices.is_null() {
        let count = CFArrayGetCount(devices);
        for index in 0..count {
            let device = CFArrayGetValueAtIndex(devices, index)
                as IOHIDDeviceRef;
            if device.is_null() {
                continue;
            }
            let vendor = cf_number_u16(IOHIDDeviceGetProperty(
                device,
                CFStringCreateWithCString(std::ptr::null(),
                    b"VendorID\0".as_ptr() as *const c_char, 0x0800_0100),
            ));
            let product = cf_number_u16(IOHIDDeviceGetProperty(
                device,
                CFStringCreateWithCString(std::ptr::null(),
                    b"ProductID\0".as_ptr() as *const c_char, 0x0800_0100),
            ));
            let name = cf_string_value(IOHIDDeviceGetProperty(
                device,
                CFStringCreateWithCString(std::ptr::null(),
                    b"Product\0".as_ptr() as *const c_char, 0x0800_0100),
            ));
            let usage_page = cf_number_u16(IOHIDDeviceGetProperty(
                device,
                CFStringCreateWithCString(std::ptr::null(),
                    b"PrimaryUsagePage\0".as_ptr() as *const c_char,
                    0x0800_0100),
            ));
            let usage = cf_number_u16(IOHIDDeviceGetProperty(
                device,
                CFStringCreateWithCString(std::ptr::null(),
                    b"PrimaryUsage\0".as_ptr() as *const c_char, 0x0800_0100),
            ));
            // Generic desktop page 1: keyboard usage 6, mouse usage 2.
            let is_keyboard = usage_page == 1 && usage == 6;
            let is_mouse = usage_page == 1 && usage == 2;
            if !is_keyboard && !is_mouse {
                continue;
            }
            if vendor == 0 && product == 0 {
                continue; // built-in aggregates without ids - skip
            }
            let fallback = if is_keyboard {
                format!("Keyboard {:04x}:{:04x}", vendor, product)
            } else {
                format!("Mouse {:04x}:{:04x}", vendor, product)
            };
            found.push(DeviceInfo {
                path: format!("{:p}", device),
                name: if name.is_empty() { fallback } else { name },
                id: InputId { vendor, product },
                keys: if is_keyboard { keyboard_key_list() }
                      else { mouse_key_list() },
                is_pointer: is_mouse,
                is_joystick: false,
            });
        }
        CFRelease(devices);
    }
    IOHIDManagerClose(manager, kIOHIDOptionsTypeNone);
    CFRelease(manager);
    found
}
