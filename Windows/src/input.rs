// Made with Open Code (AI) for the world
//! Input on Windows: raw input delivers WHICH device produced an event
//! (device attribution - the "active device"), the low level hooks
//! decide whether the original event is swallowed (when the active
//! profile remaps it) and SendInput replays the mapped behaviour.
//!
//! Why "active device" instead of per-device blocking like the Linux
//! uinput grab: Windows low level hooks carry no device id, and
//! blocking a SINGLE device without a kernel driver is not possible.
//! The model: the profile of the device you last used applies; the
//! moment you touch another device, that device's profile takes over.
//! (A per-device kernel driver is the documented roadmap item.)

use std::collections::BTreeMap;

use crate::ffi::*;

use kru_core::engine::{self, Engine, OutputEvent};
use kru_core::keys::KeyCode;
use kru_core::profile::Profile;

/// Everything the input layer needs from the app (owned by app.rs).
pub struct InputState {
    /// One engine per device identity (vendor:product).
    pub engines: BTreeMap<String, Engine>,
    /// Devices of this session by identity.
    pub identities: BTreeMap<String, String>,
    /// The device of the last real input event.
    pub active: Option<String>,
    /// Current pointer scale of the active device (DPI rules).
    pub rel_scale: f64,
    /// Hidden window that owns hooks, raw input and the tray.
    pub window: HWND,
    /// Set while our own SendInput events are in flight (loop guard).
    pub injecting: bool,
    /// Engine time source (ms).
    pub now_ms: u64,
}

impl InputState {
    pub fn new(window: HWND) -> InputState {
        InputState {
            engines: BTreeMap::new(),
            identities: BTreeMap::new(),
            active: None,
            rel_scale: 1.0,
            window,
            injecting: false,
            now_ms: 0,
        }
    }
}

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

pub const TRAY_CALLBACK: UINT = WM_APP + 1;
pub const TIMER_REFRESH: usize = 1;

/// Installs raw input (keyboard + mouse) on the app window.
pub unsafe fn register_raw_input(window: HWND) -> bool {
    let devices = [
        RAWINPUTDEVICE {
            usUsagePage: 1, // generic desktop
            usUsage: 6,     // keyboard
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: window,
        },
        RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2, // mouse
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: window,
        },
    ];
    RegisterRawInputDevices(
        devices.as_ptr(),
        devices.len() as UINT,
        std::mem::size_of::<RAWINPUTDEVICE>() as UINT,
    ) == TRUE
}

/// Processes one WM_INPUT: updates the active device attribution.
/// Raw input is the only user mode API that tells us WHICH device
/// produced an event - that is the whole point of this function.
pub unsafe fn on_raw_input(state: &mut InputState, lparam: LPARAM) {
    let mut size: UINT = 0;
    GetRawInputData(lparam as HRAWINPUT, RID_INPUT, std::ptr::null_mut(),
                    &mut size, std::mem::size_of::<RAWINPUTHEADER>() as UINT);
    if size == 0 || size as usize > 4096 {
        return;
    }
    let mut buffer = vec![0u8; size as usize];
    if GetRawInputData(lparam as HRAWINPUT, RID_INPUT,
                       buffer.as_mut_ptr() as *mut std::ffi::c_void,
                       &mut size,
                       std::mem::size_of::<RAWINPUTHEADER>() as UINT) == 0 {
        return;
    }
    let raw = &*(buffer.as_ptr() as *const RAWINPUT);
    if raw.header.hDevice.is_null() {
        return; // aggregated/system device - no attribution change
    }
    // The handle -> identity resolution happens through the handle map
    // kept by app.rs (HANDLE values are stable for the whole login).
    crate::app::attribute_handle(state, raw.header.hDevice);
}

/// Does the active engine remap this key?
fn engine_wants(state: &InputState, code: KeyCode) -> bool {
    let Some(identity) = state.active.as_ref() else { return false };
    let Some(engine) = state.engines.get(identity) else { return false };
    !engine::behaviors_of(&engine.profile, code).is_empty()
        || engine.key_in_combos(code)
}

/// Runs a key through the active engine and executes its output.
/// Returns true when the event was handled (caller swallows it).
pub unsafe fn feed_key(state: &mut InputState, code: KeyCode, pressed: bool) -> bool {
    let identity = match state.active.clone() {
        Some(value) => value,
        None => return false,
    };
    let mut engine = match state.engines.remove(&identity) {
        Some(value) => value,
        None => return false,
    };
    state.now_ms = now_ms();
    let events: Vec<OutputEvent> = engine.on_key(code, pressed, state.now_ms);
    state.engines.insert(identity, engine);
    if events.is_empty() {
        return false;
    }
    state.injecting = true;
    crate::app::execute(state, &events);
    state.injecting = false;
    true
}

/// The keyboard low level hook: swallows exactly the keys the active
/// profile remaps, everything else (and everything we injected
/// ourselves) passes through untouched.
pub unsafe extern "system" fn keyboard_hook(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam);
    }
    let state = match crate::app::input_state() {
        Some(value) => value,
        None => return CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam),
    };
    let key = &*(lparam as *const KBDLLHOOKSTRUCT);
    let injected = key.flags & (LLMHF_INJECTED as DWORD
        | LLMHF_LOWER_IL_INJECTED as DWORD) != 0;
    if !injected && !state.injecting {
        let message = wparam as UINT;
        let pressed = message == WM_KEYDOWN || message == WM_SYSKEYDOWN;
        let extended = key.flags & 1 != 0; // LLKHF_EXTENDED
        if let Some(key_code) = crate::output::scan_to_key(
            key.scanCode as u16, extended) {
            if engine_wants(&*state, key_code) {
                if feed_key(&mut *state, key_code, pressed) {
                    return 1; // swallowed - the engine output replaces it
                }
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

/// The mouse low level hook: buttons/wheel like the keyboard hook,
/// movements only when a DPI rule changed the pointer scale.
pub unsafe extern "system" fn mouse_hook(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam);
    }
    let state = match crate::app::input_state() {
        Some(value) => value,
        None => return CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam),
    };
    let mouse = &*(lparam as *const MSLLHOOKSTRUCT);
    let injected = mouse.flags & (LLMHF_INJECTED as DWORD
        | LLMHF_LOWER_IL_INJECTED as DWORD) != 0;
    if injected || state.injecting {
        return CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam);
    }
    let message = wparam as UINT;

    // Buttons -> profile key codes.
    let button: Option<KeyCode> = match message {
        WM_LBUTTONDOWN | WM_LBUTTONUP => kru_core::keys::key_code("btn_left"),
        WM_RBUTTONDOWN | WM_RBUTTONUP => kru_core::keys::key_code("btn_right"),
        WM_MBUTTONDOWN | WM_MBUTTONUP => kru_core::keys::key_code("btn_middle"),
        WM_XBUTTONDOWN | WM_XBUTTONUP => {
            let extra = (mouse.mouseData >> 16) as u16;
            if extra == XBUTTON1 { kru_core::keys::key_code("btn_side") }
            else { kru_core::keys::key_code("btn_extra") }
        }
        _ => None,
    };
    if let Some(key_code) = button {
        let pressed = message == WM_LBUTTONDOWN || message == WM_RBUTTONDOWN
            || message == WM_MBUTTONDOWN || message == WM_XBUTTONDOWN;
        if engine_wants(&*state, key_code) && feed_key(&mut *state, key_code, pressed) {
            return 1;
        }
        return CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam);
    }

    // Movement: replay scaled when a DPI rule is active.
    if (state.rel_scale - 1.0).abs() > 0.001 {
        let dx = mouse.pt_x - LAST_POS.0;
        let dy = mouse.pt_y - LAST_POS.1;
        LAST_POS.0 = mouse.pt_x;
        LAST_POS.1 = mouse.pt_y;
        if dx != 0 || dy != 0 {
            let scale = state.rel_scale;
            let scaled_dx = (dx as f64 * scale).round() as i32;
            let scaled_dy = (dy as f64 * scale).round() as i32;
            // The residual keeps the pointer exact over time.
            RESIDUAL.0 += dx as f64 * scale - scaled_dx as f64;
            RESIDUAL.1 += dy as f64 * scale - scaled_dy as f64;
            let mut send_dx = scaled_dx;
            let mut send_dy = scaled_dy;
            if RESIDUAL.0.abs() >= 1.0 {
                let whole = RESIDUAL.0 as i32;
                send_dx += whole;
                RESIDUAL.0 -= whole as f64;
            }
            if RESIDUAL.1.abs() >= 1.0 {
                let whole = RESIDUAL.1 as i32;
                send_dy += whole;
                RESIDUAL.1 -= whole as f64;
            }
            if send_dx != 0 || send_dy != 0 {
                state.injecting = true;
                crate::output::move_relative(send_dx, send_dy);
                state.injecting = false;
            }
            return 1; // the scaled movement replaces the original
        }
        return 1; // while scaling is active, nothing passes twice
    }

    // Wheel events are not part of the profile vocabulary (wheels are
    // ACTIONS, not inputs - exactly like the Linux version), so they
    // always pass through here.
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

static mut LAST_POS: (i32, i32) = (0, 0);
static mut RESIDUAL: (f64, f64) = (0.0, 0.0);

/// Loads the profiles of a device into its engine (initial + switches).
pub fn engine_for(profile: Profile) -> Engine {
    Engine::new(profile)
}
