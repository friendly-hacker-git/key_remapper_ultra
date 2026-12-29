// Made with Open Code (AI) for the world
//! Sending input on macOS: CGEventPost with keyboard events (virtual
//! key codes of the shared table), unicode text, scroll wheel steps
//! and scaled mouse movements. No administrator rights - the events
//! carry our own source so the tap does not swallow them again.

use crate::ffi::*;
use crate::keys_mac;
use kru_core::action::ScrollDir;
use kru_core::keys::KeyCode;

static mut SOURCE: CGEventSourceRef = std::ptr::null();

/// The shared event source (created once; unowned events of the HID
/// system source would loop back into the tap).
pub unsafe fn source() -> CGEventSourceRef {
    if SOURCE.is_null() {
        SOURCE = CGEventSourceCreate(1); // kCGEventSourceStateHIDSystem
    }
    SOURCE
}

/// Marks our own events so the tap passes them through (the userdata
/// of the source carries a magic value, see events.rs).
pub unsafe fn source_is_ours(event: CGEventRef) -> bool {
    let event_source = CGEventGetSource(event);
    if event_source.is_null() {
        return false;
    }
    CGEventSourceGetUserData(event_source) == 0x4B52_5521 // "KRU!"
}

unsafe fn post(event: CGEventRef) {
    if !event.is_null() {
        CGEventSetSource(event, source());
        CGEventPost(kCGSessionEventTap, event);
        CFRelease(event);
    }
}

/// Press or release one key of the profile vocabulary.
pub fn key(code: KeyCode, pressed: bool) -> bool {
    let name = kru_core::keys::key_name(code);
    let Some(virtual_key) = keys_mac::mac_keycode(&name) else {
        return false;
    };
    unsafe {
        let event = CGEventCreateKeyboardEvent(
            source(), virtual_key as u16, if pressed { 1 } else { 0 });
        post(event);
    }
    true
}

/// Types text via unicode string events (every layout).
pub fn text(value: &str) {
    let units: Vec<u16> = value.encode_utf16().collect();
    if units.is_empty() {
        return;
    }
    unsafe {
        for unit in units {
            let event = CGEventCreateKeyboardEvent(source(), 0, 1);
            if event.is_null() {
                continue;
            }
            CGEventKeyboardSetUnicodeString(event, 1, &unit);
            let release = CGEventCreateKeyboardEvent(source(), 0, 0);
            if !release.is_null() {
                CGEventKeyboardSetUnicodeString(release, 1, &unit);
                // keep the source before posting
                CGEventSetSource(event, source());
                CGEventSetSource(release, source());
                CGEventPost(kCGSessionEventTap, event);
                CGEventPost(kCGSessionEventTap, release);
                CFRelease(event);
                CFRelease(release);
            } else {
                post(event);
            }
        }
    }
}

/// One wheel step (or a wheel click = middle button).
pub fn wheel(dir: ScrollDir) {
    if dir == ScrollDir::Click {
        // Wheel click is the middle button: press + release.
        for pressed in [true, false] {
            let Some(code) = kru_core::keys::key_code("btn_middle") else {
                return;
            };
            let _ = key(code, pressed);
        }
        return;
    }
    let (wheel1, wheel2): (i32, i32) = match dir {
        ScrollDir::Up => (1, 0),
        ScrollDir::Down => (-1, 0),
        ScrollDir::Left => (0, -1),
        ScrollDir::Right => (0, 1),
        ScrollDir::Click => return,
    };
    unsafe {
        let event = CGEventCreateScrollWheelEvent2(
            source(), kCGScrollEventUnitLine, 2, wheel1, wheel2, 0);
        post(event);
    }
}

/// Scaled relative mouse movement (pointer speed / "DPI" rules).
pub fn move_relative(dx: i32, dy: i32) {
    unsafe {
        let event = CGEventCreateMouseEvent(
            source(), kCGEventMouseMoved,
            CGPoint { x: 0.0, y: 0.0 }, 0);
        if event.is_null() {
            return;
        }
        CGEventSetDoubleValueField(event, kCGMouseEventDeltaX, dx as f64);
        CGEventSetDoubleValueField(event, kCGMouseEventDeltaY, dy as f64);
        post(event);
    }
}

/// Joystick axes need a virtual driver on macOS - reported by the
/// engine output handler as a notification instead.
pub fn joystick_unsupported() {}
