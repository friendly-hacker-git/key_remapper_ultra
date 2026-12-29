// Made with Open Code (AI) for the world
//! Input on macOS: the CGEventTap reads (and can swallow) events of
//! the whole session; IOHIDManager value callbacks tell us WHICH
//! device produced them (device attribution - the "active device").
//!
//! Why "active device" instead of per-device blocking: a session tap
//! carries no device id, and filtering a SINGLE device is not possible
//! with the public APIs (the same model as the Windows port). The
//! profile of the device you last used applies; touching another
//! device switches to its profile. Blocking the original key when the
//! active profile remaps it needs the Accessibility permission (System
//! Settings > Privacy & Security > Accessibility) - no admin rights.

use crate::app;
use std::os::raw::c_char;
use std::os::raw::c_void;
use crate::ffi::*;
use crate::keys_mac;
use crate::output;
use kru_core::engine::{self, OutputEvent};
use kru_core::keys::KeyCode;

static mut TAP: CGEventTapRef = std::ptr::null_mut();

/// Monotonic milliseconds (engine clock).
pub fn now_ms() -> u64 {
    use std::time::Instant;
    static mut START: Option<Instant> = None;
    unsafe {
        let start = match START {
            Some(value) => value,
            None => {
                let value = Instant::now();
                START = Some(value);
                value
            }
        };
        start.elapsed().as_millis() as u64
    }
}

/// Swallowed callback result (NULL).
const SWALLOW: CGEventRef = std::ptr::null_mut();

unsafe fn source_is_ours(event: CGEventRef) -> bool {
    // Our own posted events carry our process id in the source - the
    // tap passes them through (loop guard).
    let pid = CGEventGetIntegerValueField(event, kCGEventSourceUnixProcessID);
    pid == std::process::id() as i64
}

unsafe fn engine_wants(state: &app::State, code: KeyCode) -> bool {
    let Some(identity) = state.active.as_ref() else { return false };
    let Some(engine) = state.engines.get(identity) else { return false };
    !engine::behaviors_of(&engine.profile, code).is_empty()
        || engine.key_in_combos(code)
}

unsafe fn feed_key(state: &mut app::State, code: KeyCode, pressed: bool) -> bool {
    let identity = match state.active.clone() {
        Some(value) => value,
        None => return false,
    };
    let mut engine = match state.engines.remove(&identity) {
        Some(value) => value,
        None => return false,
    };
    let events: Vec<OutputEvent> =
        engine.on_key(code, pressed, now_ms());
    state.engines.insert(identity, engine);
    if events.is_empty() {
        return false;
    }
    app::execute(state, &events);
    true
}

/// The session event tap: swallows exactly the keys the active
/// profile remaps, everything else passes through.
pub unsafe extern "C" fn tap_callback(
    _proxy: *mut c_void,
    event_type: CGEventType,
    event: CGEventRef,
    _user_info: *mut c_void,
) -> CGEventRef {
    if source_is_ours(event) {
        return event;
    }
    let state = match app::state() {
        Some(value) => value,
        None => return event,
    };

    // Keyboard: key down / key up.
    if event_type == kCGEventKeyDown || event_type == kCGEventKeyUp {
        let virtual_key =
            CGEventGetIntegerValueField(event, kCGKeyboardEventKeycode)
                as u16 as u8;
        let Some(code) = keys_mac::mac_to_key(virtual_key) else {
            return event;
        };
        let pressed = event_type == kCGEventKeyDown;
        if engine_wants(&*state, code)
            && feed_key(&mut *state, code, pressed) {
            return SWALLOW;
        }
        return event;
    }

    // Modifiers arrive as FlagsChanged: feed the modifier key itself.
    if event_type == kCGEventFlagsChanged {
        let virtual_key =
            CGEventGetIntegerValueField(event, kCGKeyboardEventKeycode)
                as u16 as u8;
        if !keys_mac::is_modifier(virtual_key) {
            return event;
        }
        let Some(code) = keys_mac::mac_to_key(virtual_key) else {
            return event;
        };
        // The new flags tell press or release of THIS modifier.
        let flags = CGEventGetFlags(event);
        let active = match virtual_key {
            55 | 58 | 61 => flags & kCGEventFlagMaskCommand != 0
                || flags & kCGEventFlagMaskAlternate != 0,
            56 | 60 => flags & kCGEventFlagMaskShift != 0,
            59 | 62 => flags & kCGEventFlagMaskControl != 0,
            57 => flags & 0x0001_0000 != 0, // alpha shift (caps lock)
            _ => false,
        };
        if engine_wants(&*state, code)
            && feed_key(&mut *state, code, active) {
            return SWALLOW;
        }
        return event;
    }

    // Mouse buttons (mask covers left/right/other).
    if (kCGEventLeftMouseDown..=kCGEventRightMouseUp).contains(&event_type)
        || (kCGEventOtherMouseDown..=kCGEventOtherMouseUp)
            .contains(&event_type)
    {
        let button = CGEventGetIntegerValueField(
            event, kCGMouseEventButtonNumber);
        let Some(code) = keys_mac::button_to_key(button) else {
            return event;
        };
        let pressed = event_type == kCGEventLeftMouseDown
            || event_type == kCGEventRightMouseDown
            || event_type == kCGEventOtherMouseDown;
        if engine_wants(&*state, code)
            && feed_key(&mut *state, code, pressed) {
            return SWALLOW;
        }
        return event;
    }

    // Movement: replay scaled while a DPI rule is active.
    if event_type == kCGEventMouseMoved
        || (kCGEventLeftMouseDragged..=kCGEventRightMouseDragged)
            .contains(&event_type)
    {
        if (state.rel_scale - 1.0).abs() < 0.001 {
            return event;
        }
        let dx = CGEventGetDoubleValueField(event, kCGMouseEventDeltaX);
        let dy = CGEventGetDoubleValueField(event, kCGMouseEventDeltaY);
        let scale = state.rel_scale;
        output::move_relative((dx * scale) as i32, (dy * scale) as i32);
        return SWALLOW;
    }

    // Wheels are actions, not inputs (same as the other ports).
    event
}

/// Installs the tap on the current run loop.
pub unsafe fn install() -> bool {
    let mask: CGEventMask = 1 << kCGEventKeyDown
        | 1 << kCGEventKeyUp
        | 1 << kCGEventFlagsChanged
        | 1 << kCGEventLeftMouseDown
        | 1 << kCGEventLeftMouseUp
        | 1 << kCGEventRightMouseDown
        | 1 << kCGEventRightMouseUp
        | 1 << kCGEventOtherMouseDown
        | 1 << kCGEventOtherMouseUp
        | 1 << kCGEventMouseMoved
        | 1 << kCGEventLeftMouseDragged
        | 1 << kCGEventRightMouseDragged
        | 1 << kCGEventOtherMouseDragged;
    let tap = CGEventTapCreate(
        kCGSessionEventTap,
        kCGHeadInsertEventTap,
        kCGEventTapOptionDefault,
        mask,
        Some(tap_callback),
        std::ptr::null_mut(),
    );
    if tap.is_null() {
        return false; // accessibility permission missing
    }
    TAP = tap;
    let source = CGEventTapGetEventSource(tap);
    if !source.is_null() {
        let run_loop = CFRunLoopGetCurrent();
        let mode = CFStringCreateWithCString(
            std::ptr::null(), b"kCFRunLoopDefaultMode\0".as_ptr()
                as *const c_char, 0x0800_0100);
        CFRunLoopAddSource(run_loop, source, mode);
    }
    true
}

/// Re-enables the tap after a timeout (the system may disable it).
pub unsafe fn ensure_enabled() {
    if !TAP.is_null() {
        CGEventTapEnable(TAP, 1);
    }
}

// keep OutputEvent imported for the doc reference above
#[allow(dead_code)]
fn _type_check(_event: OutputEvent) {}
