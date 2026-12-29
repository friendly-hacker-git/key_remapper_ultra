// Made with Open Code (AI) for the world
//! The application core: owns the store, the engines, the hidden
//! window (raw input + hooks + tray) and the message loop. Everything
//! runs on ONE thread - the low level hooks call back into the thread
//! that installed them, so no locking is ever needed.

use std::collections::BTreeMap;

use crate::devices::{self, DeviceInfo};
use crate::ffi::*;
use crate::input::{self, InputState};
use crate::store::Store;
use crate::tray;
use kru_core::action::Action;
use kru_core::engine::{Engine, OutputEvent};
use kru_core::profile::Profile;

/// Message: rebuild engines / refresh the GUI.
pub const WM_REFRESH: UINT = WM_APP + 2;
/// Message: the hidden window was created.
pub const WM_CREATED: UINT = WM_APP + 3;

pub struct App {
    pub store: Store,
    pub problems: Vec<String>,
    /// All devices of this session by identity.
    pub devices: BTreeMap<String, DeviceInfo>,
    /// Raw input device handles by identity (for attribution).
    pub handles: BTreeMap<usize, String>,
    /// The input state (engines + attribution + scale).
    pub state: InputState,
    /// The hidden window (tray + raw input + hooks).
    pub window: HWND,
    /// The main window (created on demand, hidden = closed).
    pub main_window: HWND,
    /// The editor window (one at a time).
    pub editor: Option<crate::editor::EditorHandle>,
    /// True once the quit path started.
    pub quitting: bool,
    /// Joystick limitation reported once per run.
    pub joystick_note_shown: bool,
}

static mut APP: Option<*mut App> = None;

/// Access from the hooks (all on the main thread).
pub unsafe fn input_state() -> Option<&'static mut InputState> {
    match APP {
        Some(pointer) => Some(&mut (*pointer).state),
        None => None,
    }
}

pub unsafe fn app() -> Option<&'static mut App> {
    match APP {
        Some(pointer) => Some(&mut *pointer),
        None => None,
    }
}

/// Resolves a raw input device handle to an identity and makes that
/// device the active one (device attribution, see input.rs).
pub unsafe fn attribute_handle(state: &mut InputState, handle: HANDLE) {
    let identity = match app() {
        Some(application) => application.handles.get(&(handle as usize)).cloned(),
        None => None,
    };
    if let Some(identity) = identity {
        if state.active.as_deref() != Some(identity.as_str()) {
            state.active = Some(identity.clone());
            // Adopt the last used profile of the newly active device.
            if let Some(application) = app() {
                application.activate_default_profile(&identity);
                if application.main_window.is_null() == false {
                    crate::gui::refresh(application.main_window);
                }
            }
        }
    }
}

impl App {
    /// Loads a profile into the device engine (identity stays).
    fn set_engine_profile(&mut self, identity: &str, profile: Profile) {
        self.state.rel_scale = 1.0;
        self.state.engines.insert(
            identity.to_string(),
            Engine::new(profile),
        );
    }

    /// The profile the device used last (or the first matching one).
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

    /// Applies the remembered profile of a device (on activation).
    pub fn activate_default_profile(&mut self, identity: &str) {
        if let Some(profile) = self.default_profile(identity) {
            self.set_engine_profile(identity, profile);
        }
    }

    /// Switches the profile of a device (tray menu, GUI, rules).
    pub fn switch_profile(&mut self, identity: &str, name: &str) {
        if let Some(profile) = self.store.find(identity, name).cloned() {
            self.set_engine_profile(identity, profile.clone());
            self.store.set_last_used(identity, &profile.name);
            unsafe {
                tray::balloon(
                    self.window,
                    "Key Remapper Ultra",
                    &format!("{}: profile \"{}\" is active.",
                             self.devices.get(identity)
                                 .map(|d| d.name.clone())
                                 .unwrap_or_else(|| identity.to_string()),
                             profile.name),
                );
            }
        }
    }

    /// Scans devices, wires handles to identities, loads engines.
    pub fn refresh_devices(&mut self) {
        unsafe {
            let found = devices::scan();
            self.devices.clear();
            self.handles.clear();
            for device in found {
                let identity = device.identity();
                self.handles
                    .insert(raw_input_handle(&device.path), identity.clone());
                self.devices.insert(identity, device);
            }
        }
        // Engines for every device that has a profile.
        let identities: Vec<String> = self.devices.keys().cloned().collect();
        for identity in identities {
            if !self.state.engines.contains_key(&identity) {
                self.activate_default_profile(&identity);
            }
        }
        // Drop engines of removed devices.
        let stale: Vec<String> = self
            .state
            .engines
            .keys()
            .filter(|identity| !self.devices.contains_key(*identity))
            .cloned()
            .collect();
        for identity in stale {
            self.state.engines.remove(&identity);
            if self.state.active.as_deref() == Some(identity.as_str()) {
                self.state.active = None;
            }
        }
        // First run: the first device with a profile becomes active.
        if self.state.active.is_none() {
            if let Some(identity) = self
                .state
                .engines
                .keys()
                .next()
                .cloned()
            {
                self.state.active = Some(identity);
            }
        }
    }

    /// Per-app rules: the rules of the ACTIVE profile decide which
    /// profile the device uses while a program runs (same semantics
    /// as the Linux daemon, profiles stay portable).
    pub fn apply_app_rules(&mut self) {
        use kru_core::apprules::DefaultPolicy::*;
        let Some(identity) = self.state.active.clone() else { return };
        // Rules + base profile: the running engine, or (while the
        // device is on "hardware default") the remembered profile.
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
        let process = unsafe { foreground_process() };
        let desired = match rules.profile_for(&process) {
            Some(profile) => profile.to_string(),
            None => match &rules.default {
                Keep => base.clone(),
                Hardware => "hardware default".to_string(),
                Profile(name) => name.clone(),
            },
        };
        if desired == "hardware default" {
            // Drop the mapping: without an engine every key passes
            // through unchanged (the Windows "hardware default").
            self.state.engines.remove(&identity);
            return;
        }
        let current = if mapped {
            Some(self.state.engines.get(&identity)
                .map(|engine| engine.profile_name().to_string()))
        } else {
            None
        };
        if current.flatten().map(|current|
            !desired.eq_ignore_ascii_case(&current))
            .unwrap_or(true)
        {
            self.switch_profile(&identity, &desired);
        }
    }

    /// Quit: releases everything (restore or keep, like the settings).
    pub fn quit(&mut self) {
        if self.quitting {
            return;
        }
        self.quitting = true;
        // Collect the release events of every engine first (restore
        // gives all keys their standard function back), then execute
        // them without the engines being borrowed.
        let mut events = Vec::new();
        for engine in self.state.engines.values_mut() {
            if self.store.settings.exit_behaviour
                == kru_core::settings::ExitBehaviour::Restore
            {
                events.extend(engine.release_everything());
            }
        }
        self.state.rel_scale = 1.0;
        unsafe {
            execute(&mut self.state, &events);
            tray::remove(self.window);
            PostQuitMessage(0);
        }
    }
}

/// Executes engine output (the platform layer of OutputEvent).
pub unsafe fn execute(state: &mut InputState, events: &[OutputEvent]) {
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
                        tray::balloon(
                            application.window,
                            "Key Remapper Ultra",
                            "Joystick emulation needs a virtual driver on \
                             Windows (planned). The rule was skipped.",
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
                    if let Some(identity) = application.state.active.clone() {
                        application.switch_profile(&identity, name);
                    }
                }
            }
            OutputEvent::Notify(message) => {
                if let Some(application) = app() {
                    tray::balloon(application.window, "Key Remapper Ultra",
                                  message);
                }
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
            let arguments = parts.join(" ");
            shell_open(&program, &arguments);
        }
        Action::File(path) => shell_open(path, ""),
        Action::Script(path) => shell_open(path, ""),
        Action::Command(line) => {
            let wide = to_wide(&format!("cmd /C {}", line));
            let mut command: Vec<u16> = wide.clone();
            let mut startup: STARTUPINFOW = std::mem::zeroed();
            startup.cb = std::mem::size_of::<STARTUPINFOW>() as DWORD;
            let mut info: PROCESS_INFORMATION = std::mem::zeroed();
            CreateProcessW(
                std::ptr::null(),
                command.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                FALSE,
                0x0800_0000, // CREATE_NO_WINDOW
                std::ptr::null(),
                std::ptr::null(),
                &mut startup,
                &mut info,
            );
            if !info.hProcess.is_null() {
                CloseHandle(info.hProcess);
                CloseHandle(info.hThread);
            }
        }
        _ => {}
    }
}

/// Opens a program or file with the shell (default application).
unsafe fn shell_open(target: &str, arguments: &str) {
    let verb = to_wide("open");
    let file = to_wide(target);
    let args = to_wide(arguments);
    ShellExecuteW(
        std::ptr::null_mut(),
        verb.as_ptr(),
        file.as_ptr(),
        if arguments.is_empty() { std::ptr::null() } else { args.as_ptr() },
        std::ptr::null(),
        SW_SHOWNORMAL,
    );
}

/// Minimal shell style splitter (quotes group one argument).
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

/// The foreground process name (lower case, no ".exe") - the same
/// match model as the Linux process names, so profiles stay portable.
unsafe fn foreground_process() -> String {
    let window = GetForegroundWindow();
    if window.is_null() {
        return String::new();
    }
    let mut process_id: DWORD = 0;
    GetWindowThreadProcessId(window, &mut process_id);
    if process_id == 0 {
        return String::new();
    }
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE,
                              process_id);
    if process.is_null() {
        return String::new();
    }
    let mut buffer = [0u16; 1024];
    let mut size = buffer.len() as DWORD;
    let ok = QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(),
                                        &mut size);
    CloseHandle(process);
    if ok != TRUE || size == 0 {
        return String::new();
    }
    let path = String::from_utf16_lossy(&buffer[..size as usize]);
    let name = path.rsplit('\\').next().unwrap_or(&path);
    let name = name.trim_end_matches(".exe");
    name.to_ascii_lowercase()
}

/// Raw input handle of a device interface path (0 when unknown).
unsafe fn raw_input_handle(interface: &str) -> usize {
    let _ = to_wide(interface);
    let mut size: UINT = 0;
    GetRawInputDeviceInfoW(
        std::ptr::null_mut(),
        RIDI_DEVICENAME,
        std::ptr::null_mut(),
        &mut size,
    );
    let _ = size;
    // Enumerate the device list and match the interface path.
    let mut count: UINT = 0;
    GetRawInputDeviceList(std::ptr::null_mut(), &mut count,
                          std::mem::size_of::<RAWINPUTDEVICELIST>() as UINT);
    if count == 0 {
        return 0;
    }
    let mut list = vec![
        RAWINPUTDEVICELIST { hDevice: std::ptr::null_mut(), dwType: 0 };
        count as usize
    ];
    let got = GetRawInputDeviceList(
        list.as_mut_ptr(),
        &mut count,
        std::mem::size_of::<RAWINPUTDEVICELIST>() as UINT,
    );
    if got == 0 || got == u32::MAX {
        return 0;
    }
    for entry in list.iter().take(got as usize) {
        let mut name_size: UINT = 0;
        GetRawInputDeviceInfoW(entry.hDevice, RIDI_DEVICENAME,
                               std::ptr::null_mut(), &mut name_size);
        if name_size == 0 {
            continue;
        }
        let mut buffer = vec![0u16; name_size as usize + 1];
        if GetRawInputDeviceInfoW(entry.hDevice, RIDI_DEVICENAME,
                                  buffer.as_mut_ptr()
                                      as *mut std::ffi::c_void,
                                  &mut name_size) == 0 || name_size == 0 {
            continue;
        }
        let candidate = from_wide(&buffer);
        if candidate.eq_ignore_ascii_case(interface) {
            return entry.hDevice as usize;
        }
    }
    0
}

pub fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide(buffer: &[u16]) -> String {
    let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..len])
}

/// Shows a short message as tray balloon (GUI feedback channel).
pub unsafe fn tray_message(application: &mut App, text: &str) {
    tray::balloon(application.window, "Key Remapper Ultra", text);
}

/// The instance handle of this exe (needed by CreateWindowExW).
pub unsafe fn exe_instance() -> HINSTANCE {
    GetModuleHandleW(std::ptr::null())
}

/// Fills `buffer` with the FULL exe path, returns the length.
pub unsafe fn exe_path_wide(buffer: &mut [u16]) -> i32 {
    extern "system" {
        fn GetModuleFileNameW(
            hModule: HINSTANCE,
            lpFilename: *mut WCHAR,
            nSize: DWORD,
        ) -> DWORD;
    }
    let len = GetModuleFileNameW(std::ptr::null_mut(), buffer.as_mut_ptr(),
                                 buffer.len() as DWORD);
    len as i32
}

/// Fills `buffer` with the exe directory (without trailing slash),
/// returns the length in wide chars.
pub unsafe fn exe_dir_wide(buffer: &mut [u16]) -> i32 {
    let mut path = [0u16; 520];
    let len = exe_path_wide(&mut path);
    if len <= 0 {
        return 0;
    }
    let mut end = len as usize;
    while end > 0 && path[end - 1] != '\\' as u16 {
        end -= 1;
    }
    buffer[..end].copy_from_slice(&path[..end]);
    end as i32
}

// =================================================================
// window procedures
// =================================================================

/// The hidden state window: raw input, hooks callback, tray messages.
pub unsafe extern "system" fn state_window_proc(
    window: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_INPUT => {
            if let Some(state) = input_state() {
                input::on_raw_input(state, lparam);
            }
            DefWindowProcW(window, message, wparam, lparam)
        }
        input::TRAY_CALLBACK => {
            let event = (lparam & 0xFFFF) as UINT;
            if event == WM_CONTEXTMENU || event == WM_LBUTTONUP as UINT
                || event == WM_RBUTTONUP as UINT {
                let application = match app() {
                    Some(value) => value,
                    None => return 0,
                };
                let snapshot = tray_menu_data(application);
                let command = tray::open_menu(window, &snapshot);
                handle_tray_command(application, command);
            } else if event == crate::ffi::NIN_BALLOONUSERCLICK {
                // A click on a balloon opens the window.
                if let Some(application) = app() {
                    crate::gui::open_or_refresh(application);
                }
            }
            0
        }
        WM_TIMER => {
            if wparam == input::TIMER_REFRESH {
                if let Some(application) = app() {
                    application.refresh_devices();
                    application.apply_app_rules();
                    if !application.main_window.is_null() {
                        crate::gui::refresh(application.main_window);
                    }
                }
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(window, message, wparam, lparam),
    }
}

/// Snapshot for the tray menu: (identity, name, profiles, active).
unsafe fn tray_menu_data(application: &mut App) -> Vec<(String, String, Vec<String>, String)> {
    let mut snapshot = Vec::new();
    let identities: Vec<String> = application.devices.keys().cloned().collect();
    for identity in identities {
        let name = application
            .devices
            .get(&identity)
            .map(|device| device.name.clone())
            .unwrap_or_else(|| identity.clone());
        let profiles: Vec<String> = application
            .store
            .profiles_for(&identity)
            .iter()
            .map(|profile| profile.name.clone())
            .collect();
        let active = application
            .state
            .engines
            .get(&identity)
            .map(|engine| engine.profile_name().to_string())
            .unwrap_or_default();
        snapshot.push((identity, name, profiles, active));
    }
    snapshot
}

unsafe fn handle_tray_command(application: &mut App, command: usize) {
    match command {
        tray::CMD_OPEN => crate::gui::open_or_refresh(application),
        tray::CMD_STOP => application.quit(),
        tray::CMD_QUIT => application.quit(),
        0 => {}
        value if value >= tray::CMD_PROFILE_BASE => {
            let offset = value - tray::CMD_PROFILE_BASE;
            let device_index = offset / tray::DEVICE_STRIDE;
            let profile_index = offset % tray::DEVICE_STRIDE;
            let snapshot = tray_menu_data(application);
            if let Some((identity, _name, profiles, _active)) =
                snapshot.get(device_index)
            {
                if let Some(profile) = profiles.get(profile_index) {
                    let identity = identity.clone();
                    let profile = profile.clone();
                    application.switch_profile(&identity, &profile);
                }
            }
        }
        _ => {}
    }
}

// =================================================================
// start up
// =================================================================

pub unsafe fn run() -> i32 {
    let (store, problems) = Store::load();

    let instance = GetModuleHandleW(std::ptr::null());
    let class = to_wide("KRU_STATE_WINDOW");
    let tray_class = WNDCLASSW {
        style: 0,
        lpfnWndProc: Some(state_window_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: std::ptr::null_mut(),
        hCursor: LoadCursorW(std::ptr::null_mut(), 32512 as *const WCHAR),
        hbrBackground: std::ptr::null_mut(),
        lpszMenuName: std::ptr::null(),
        lpszClassName: class.as_ptr(),
    };
    RegisterClassW(&tray_class);

    let title = to_wide("Key Remapper Ultra");
    let window = CreateWindowExW(
        0,
        class.as_ptr(),
        title.as_ptr(),
        0, // invisible message window
        0, 0, 0, 0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        instance,
        std::ptr::null(),
    );
    if window.is_null() {
        return 1;
    }

    let mut application = App {
        store,
        problems,
        devices: BTreeMap::new(),
        handles: BTreeMap::new(),
        state: InputState::new(window),
        window,
        main_window: std::ptr::null_mut(),
        editor: None,
        quitting: false,
        joystick_note_shown: false,
    };
    application.refresh_devices();

    APP = Some(&mut application);

    input::register_raw_input(window);
    let keyboard_hook = SetWindowsHookExW(
        WH_KEYBOARD_LL,
        Some(input::keyboard_hook),
        instance,
        0,
    );
    let mouse_hook = SetWindowsHookExW(
        WH_MOUSE_LL,
        Some(input::mouse_hook),
        instance,
        0,
    );

    tray::add(window);
    let count = application.devices.len();
    tray::set_tip(
        window,
        &format!("Key Remapper Ultra - {} device(s)", count),
    );
    if !application.problems.is_empty() {
        tray::balloon(
            window,
            "Key Remapper Ultra",
            &format!("Some profiles could not be loaded:\n{}",
                     application.problems.join("\n")),
        );
    }

    SetTimer(window, input::TIMER_REFRESH, 2000, std::ptr::null());

    // The GUI starts hidden - the tray is the interface (project rule).
    crate::gui::create(&mut application);

    let mut message: MSG = std::mem::zeroed();
    let result;
    loop {
        let got = GetMessageW(&mut message, std::ptr::null_mut(), 0, 0);
        if got <= 0 {
            result = message.wParam as i32;
            break;
        }
        TranslateMessage(&message);
        DispatchMessageW(&message);
    }

    if !keyboard_hook.is_null() {
        UnhookWindowsHookEx(keyboard_hook);
    }
    if !mouse_hook.is_null() {
        UnhookWindowsHookEx(mouse_hook);
    }
    if !application.main_window.is_null() {
        DestroyWindow(application.main_window);
    }
    DestroyWindow(window);
    result
}
