// Made with Open Code (AI) for the world
//! The application core of the macOS port: state (engines per device,
//! active device attribution), the engine output execution, per-app
//! rules via the frontmost application, the IOHIDManager that feeds
//! the attribution and the run loop timer that keeps everything fresh.
//! Everything runs on ONE thread (the main run loop).

use std::collections::BTreeMap;

use crate::devices::{self, DeviceInfo};
use crate::events;
use crate::ffi::*;
use crate::notify;
use crate::store::Store;
use crate::tray;
use std::os::raw::c_void;
use std::os::raw::c_char;
use kru_core::action::Action;
use kru_core::apprules::DefaultPolicy;
use kru_core::engine::{Engine, OutputEvent};
use kru_core::profile::Profile;

/// The mutable input state (mirrors the other ports).
pub struct State {
    pub engines: BTreeMap<String, Engine>,
    pub devices: BTreeMap<String, DeviceInfo>,
    pub active: Option<String>,
    pub rel_scale: f64,
}

pub struct App {
    pub store: Store,
    pub problems: Vec<String>,
    pub state: State,
    pub quitting: bool,
    pub joystick_note_shown: bool,
}

static mut APP: Option<*mut App> = None;

pub unsafe fn state() -> Option<&'static mut State> {
    match APP {
        Some(pointer) => Some(&mut (*pointer).state),
        None => None,
    }
}

unsafe fn app() -> Option<&'static mut App> {
    match APP {
        Some(pointer) => Some(&mut *pointer),
        None => None,
    }
}

pub unsafe fn store_ref() -> &'static Store {
    static EMPTY: std::sync::OnceLock<Store> = std::sync::OnceLock::new();
    match app() {
        Some(application) => &application.store,
        None => EMPTY.get_or_init(Store::default),
    }
}

/// The profile folder as absolute path (tray "Open profiles folder").
pub fn profile_dir_string() -> String {
    crate::store::profile_dir().to_string_lossy().into_owned()
}

impl App {
    fn set_engine_profile(&mut self, identity: &str, profile: Profile) {
        self.state.rel_scale = 1.0;
        self.state
            .engines
            .insert(identity.to_string(), Engine::new(profile));
    }

    fn default_profile(&mut self, identity: &str) -> Option<Profile> {
        let last = self.store.last_used.get(identity).cloned();
        let found = last
            .as_deref()
            .and_then(|name| self.store.find(identity, name))
            .cloned();
        if let Some(profile) = found {
            return Some(profile);
        }
        self.store.profiles_for(identity).first().map(|p| (*p).clone())
    }

    pub fn activate_default_profile(&mut self, identity: &str) {
        if let Some(profile) = self.default_profile(identity) {
            self.set_engine_profile(identity, profile);
        }
    }

    /// Switches the profile of a device (tray, rules, actions).
    pub fn switch_profile(&mut self, identity: &str, name: &str) {
        if let Some(profile) = self.store.find(identity, name).cloned() {
            let device_name = self
                .state
                .devices
                .get(identity)
                .map(|device| device.name.clone())
                .unwrap_or_else(|| identity.to_string());
            self.set_engine_profile(identity, profile.clone());
            self.store.set_last_used(identity, &profile.name);
            unsafe {
                notify::show(
                    "Key Remapper Ultra",
                    &format!("{}: profile \"{}\" is active.",
                             device_name, profile.name),
                );
                tray::rebuild();
            }
        }
    }

    /// Rescans devices and wires engines + tray menu.
    pub fn refresh(&mut self) {
        let found = unsafe { devices::scan() };
        self.state.devices.clear();
        for device in found {
            let identity = device.identity();
            self.state.devices.insert(identity, device);
        }
        let identities: Vec<String> =
            self.state.devices.keys().cloned().collect();
        for identity in identities {
            if !self.state.engines.contains_key(&identity) {
                self.activate_default_profile(&identity);
            }
        }
        let stale: Vec<String> = self
            .state
            .engines
            .keys()
            .filter(|identity| !self.state.devices.contains_key(*identity))
            .cloned()
            .collect();
        for identity in stale {
            self.state.engines.remove(&identity);
            if self.state.active.as_deref() == Some(identity.as_str()) {
                self.state.active = None;
            }
        }
        if self.state.active.is_none() {
            if let Some(identity) = self.state.engines.keys().next().cloned()
            {
                self.state.active = Some(identity);
            }
        }
        unsafe {
            tray::rebuild();
        }
    }

    /// Per-app rules: the rules of the ACTIVE profile decide (the
    /// same semantics as the Linux daemon - profiles stay portable).
    pub fn apply_app_rules(&mut self) {
        let Some(identity) = self.state.active.clone() else { return };
        let (rules, base, mapped) = match self.state.engines.get(&identity) {
            Some(engine) => (
                engine.profile.app_rules.clone(),
                engine.profile_name().to_string(),
                true,
            ),
            None => match self
                .store
                .profiles_for(&identity)
                .first()
                .map(|profile| profile.app_rules.clone())
            {
                Some(rules) => {
                    let base = self.store.last_used.get(&identity)
                        .cloned().unwrap_or_default();
                    (rules, base, false)
                }
                None => return,
            },
        };
        let process = unsafe { frontmost_process() };
        let desired = match rules.profile_for(&process) {
            Some(profile) => profile.to_string(),
            None => match &rules.default {
                DefaultPolicy::Keep => base.clone(),
                DefaultPolicy::Hardware => "hardware default".to_string(),
                DefaultPolicy::Profile(name) => name.clone(),
            },
        };
        if desired == "hardware default" {
            self.state.engines.remove(&identity);
            unsafe { tray::rebuild(); }
            return;
        }
        let current = if mapped {
            self.state.engines.get(&identity)
                .map(|engine| engine.profile_name().to_string())
        } else {
            None
        };
        if current.map(|current| !desired.eq_ignore_ascii_case(&current))
            .unwrap_or(true)
        {
            self.switch_profile(&identity, &desired);
        }
    }
}

/// Tray callback: switch by menu position (tag encoding).
pub unsafe fn switch_by_index(device_index: usize, profile_index: usize) {
    let application = match app() {
        Some(value) => value,
        None => return,
    };
    let identities: Vec<String> =
        application.state.devices.keys().cloned().collect();
    if let Some(identity) = identities.get(device_index) {
        let profiles: Vec<String> = application
            .store
            .profiles_for(identity)
            .iter()
            .map(|profile| profile.name.clone())
            .collect();
        if let Some(profile) = profiles.get(profile_index) {
            let identity = identity.clone();
            let profile = profile.clone();
            application.switch_profile(&identity, &profile);
        }
    }
}

/// Tray callback: stop the remapper (restore or keep, per settings).
pub unsafe fn request_quit() {
    let application = match app() {
        Some(value) => value,
        None => return,
    };
    if application.quitting {
        return;
    }
    application.quitting = true;
    let mut events = Vec::new();
    for engine in application.state.engines.values_mut() {
        if application.store.settings.exit_behaviour
            == kru_core::settings::ExitBehaviour::Restore
        {
            events.extend(engine.release_everything());
        }
    }
    application.state.rel_scale = 1.0;
    execute(&mut application.state, &events);
    let run_loop = CFRunLoopGetMain();
    if !run_loop.is_null() {
        CFRunLoopStop(run_loop);
    }
}

/// Executes engine output (the platform layer of OutputEvent).
pub unsafe fn execute(state: &mut State, events: &[OutputEvent]) {
    for event in events {
        match event {
            OutputEvent::Key(code, pressed) => {
                crate::output::key(*code, *pressed);
            }
            OutputEvent::Wheel(dir) => crate::output::wheel(*dir),
            OutputEvent::Text(value) => crate::output::text(value),
            OutputEvent::Axis(_axis, _value) => {
                if let Some(application) = app() {
                    if !application.joystick_note_shown {
                        application.joystick_note_shown = true;
                        notify::show(
                            "Key Remapper Ultra",
                            "Joystick emulation needs a virtual driver on \
                             macOS (planned). The rule was skipped.",
                        );
                    }
                }
            }
            OutputEvent::RelScale(scale) => {
                state.rel_scale = *scale;
            }
            OutputEvent::Run(action) => run_action(action),
            OutputEvent::SwitchProfile(name) => {
                if let Some(application) = app() {
                    if let Some(identity) =
                        application.state.active.clone()
                    {
                        application.switch_profile(&identity, name);
                    }
                }
            }
            OutputEvent::Notify(message) => {
                notify::show("Key Remapper Ultra", message);
            }
        }
    }
}

/// External actions: programs, files, scripts and shell commands.
unsafe fn run_action(action: &Action) {
    match action {
        Action::Program(line) => {
            let mut parts = shell_split(line);
            if parts.is_empty() {
                return;
            }
            let program = parts.remove(0);
            let _ = std::process::Command::new(program)
                .args(&parts)
                .spawn();
        }
        Action::File(path) => {
            let _ = std::process::Command::new("open")
                .arg(path)
                .spawn();
        }
        Action::Script(path) => {
            let _ = std::process::Command::new("sh")
                .arg(path)
                .spawn();
        }
        Action::Command(line) => {
            let _ = std::process::Command::new("sh")
                .arg("-c")
                .arg(line)
                .spawn();
        }
        _ => {}
    }
}

fn shell_split(line: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for character in line.chars() {
        match character {
            '"' => quoted = !quoted,
            ' ' | '\t' if !quoted => {
                if !current.is_empty() {
                    parts.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(character),
        }
    }
    if !current.is_empty() {
        parts.push(current);
    }
    parts
}

/// The frontmost application name (lower case) - the same match model
/// as the process names of the other ports, profiles stay portable.
unsafe fn frontmost_process() -> String {
    let workspace = objc_msgSend(cls("NSWorkspace"), sel("sharedWorkspace"));
    if workspace.is_null() {
        return String::new();
    }
    let application = objc_msgSend(
        workspace, sel("frontmostApplication"));
    if application.is_null() {
        return String::new();
    }
    let name = objc_msgSend(application, sel("localizedName"));
    if name.is_null() {
        return String::new();
    }
    let utf8 =
        objc_msgSend(name, sel("UTF8String")) as *const c_char;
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
    String::from_utf8_lossy(&bytes).to_ascii_lowercase()
}

// =================================================================
// attribution (IOHIDManager)
// =================================================================
static mut MANAGER: IOHIDManagerRef = std::ptr::null_mut();

/// The IOHIDManager value callback: the sender IS the device - its
/// vendor/product pair resolves the identity and marks it active.
unsafe extern "C" fn hid_value_callback(
    _context: *mut c_void,
    _result: kern_return_t,
    sender: *mut c_void,
    _value: IOHIDValueRef,
) {
    if sender.is_null() {
        return;
    }
    let device = sender as IOHIDDeviceRef;
    let vendor = hid_number(device, b"VendorID\0");
    let product = hid_number(device, b"ProductID\0");
    if vendor == 0 && product == 0 {
        return;
    }
    let identity = format!("{:04x}:{:04x}", vendor, product);
    if let Some(state) = state() {
        if state.active.as_deref() != Some(identity.as_str()) {
            state.active = Some(identity.clone());
            if let Some(application) = app() {
                application.activate_default_profile(&identity);
                tray::rebuild();
            }
        }
    }
}

unsafe fn hid_number(device: IOHIDDeviceRef, key: &[u8]) -> u16 {
    let cf_key = CFStringCreateWithCString(
        std::ptr::null(),
        key.as_ptr() as *const c_char,
        0x0800_0100,
    );
    if cf_key.is_null() {
        return 0;
    }
    let value = IOHIDDeviceGetProperty(device, cf_key);
    CFRelease(cf_key);
    if value.is_null() {
        return 0;
    }
    let number = objc_msgSend(value as id, sel("intValue")) as isize;
    number as u16
}

// =================================================================
// run loop timer
// =================================================================
unsafe extern "C" fn refresh_timer(
    _timer: CFRunLoopTimerRef,
    _info: *mut c_void,
) {
    events::ensure_enabled();
    if let Some(application) = app() {
        application.refresh();
        application.apply_app_rules();
    }
}

// =================================================================
// start up
// =================================================================
pub unsafe fn run() -> i32 {
    let (store, problems) = Store::load();
    let mut application = App {
        store,
        problems,
        state: State {
            engines: BTreeMap::new(),
            devices: BTreeMap::new(),
            active: None,
            rel_scale: 1.0,
        },
        quitting: false,
        joystick_note_shown: false,
    };
    application.refresh();
    if !application.problems.is_empty() {
        notify::show(
            "Key Remapper Ultra",
            &format!("Some profiles could not be loaded:\n{}",
                     application.problems.join("\n")),
        );
    }

    let run_loop = CFRunLoopGetMain();
    if run_loop.is_null() {
        return 1;
    }
    let mode = CFStringCreateWithCString(
        std::ptr::null(),
        b"kCFRunLoopDefaultMode\0".as_ptr() as *const c_char,
        0x0800_0100,
    );

    // 1) The event tap (needs the Accessibility permission).
    if !events::install() {
        notify::show(
            "Key Remapper Ultra",
            "The Accessibility permission is missing (System Settings > \
             Privacy & Security > Accessibility). Enable it for this \
             program, then start it again.",
        );
    }

    // 2) The IOHIDManager for the device attribution.
    let manager = IOHIDManagerCreate(
        std::ptr::null(), kIOHIDOptionsTypeNone);
    if !manager.is_null() {
        IOHIDManagerSetDeviceMatching(manager, std::ptr::null());
        if IOHIDManagerOpen(manager, kIOHIDOptionsTypeNone) == 0 {
            IOHIDManagerRegisterInputValueCallback(
                manager,
                Some(hid_value_callback),
                std::ptr::null_mut(),
            );
            IOHIDManagerScheduleWithRunLoop(manager, run_loop, mode);
            MANAGER = manager;
        }
    }

    // 3) The tray menu (control centre, per project rule).
    tray::rebuild();

    // 4) The refresh timer (2 s): devices, app rules, tap watchdog.
    let timer = CFRunLoopTimerCreate(
        std::ptr::null(),
        2.0,       // fire delay
        2.0,       // interval
        0,
        0,
        Some(refresh_timer),
        std::ptr::null(),
    );
    if !timer.is_null() {
        CFRunLoopAddTimer(run_loop, timer, mode);
    }

    APP = Some(&mut application);
    application.refresh();

    CFRunLoopRun();

    if !timer.is_null() {
        CFRunLoopTimerInvalidate(timer);
        CFRelease(timer);
    }
    if !MANAGER.is_null() {
        IOHIDManagerClose(MANAGER, kIOHIDOptionsTypeNone);
        CFRelease(MANAGER);
        MANAGER = std::ptr::null_mut();
    }
    0
}
