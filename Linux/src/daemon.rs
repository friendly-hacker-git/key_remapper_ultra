// Made with Open Code (AI) for the world
//! The background daemon: one worker thread per managed device, a
//! control socket for the GUI/CLI, automatic profiles per running
//! program and silent 3 second notifications.
//!
//! Resource behaviour (the design goal): a device WITHOUT a profile is
//! never grabbed and has no thread at all. Managed threads wake up 40
//! times per second for at most a few microseconds - on a two core /
//! 1 GB machine the daemon is practically invisible. Nothing runs
//! while nothing changes.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::linux::{DeviceInfo, EvdevDevice, RawEvent, UinputDevice, list_devices};
use crate::store::Store;
use kru_core::action::Action;
use kru_core::engine::{Engine, OutputEvent};
use kru_core::profile::Profile;

static EXIT_REQUESTED: AtomicBool = AtomicBool::new(false);

extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
}

extern "C" fn handle_signal(_signum: i32) {
    EXIT_REQUESTED.store(true, Ordering::SeqCst);
}

/// The socket path of the running daemon (GUI and CLI speak to it).
pub fn socket_path() -> std::path::PathBuf {
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") {
        if !dir.is_empty() {
            return std::path::Path::new(&dir).join("key-remapper-ultra.sock");
        }
    }
    std::path::PathBuf::from(format!("/tmp/key-remapper-ultra-{}.sock", user_id()))
}

fn user_id() -> u32 {
    extern "C" {
        fn getuid() -> u32;
    }
    unsafe { getuid() }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// A command from the GUI/CLI to one device worker.
#[derive(Debug, Clone)]
pub enum DeviceCommand {
    SwitchProfile(String),
    /// Follows the per-app rules (main thread decided the target).
    EnsureProfile(String),
    ToggleAntiLock,
    ReloadProfile,
    Exit,
}

/// Everything the GUI needs to know about one managed device.
#[derive(Debug, Clone)]
pub struct DeviceStatus {
    pub path: String,
    pub name: String,
    pub identity: String,
    pub profile: String,
    pub profile_count: usize,
    pub anti_lock: bool,
    pub pointer_step: u32,
}

pub struct WorkerHandle {
    pub sender: std::sync::mpsc::Sender<DeviceCommand>,
    pub status: DeviceStatus,
}

struct Shared {
    store: Mutex<Store>,
    statuses: Mutex<Vec<DeviceStatus>>,
}

/// Notification without sound, 3 seconds, via notify-send when present
/// (the GUI would also work, but the daemon must not depend on it).
fn notify(message: &str) {
    if which("notify-send").is_none() {
        return; // silent: notifications are a comfort, never a must
    }
    let _ = std::process::Command::new("notify-send")
        .args(["-t", "3000", "-c", "input", "Key Remapper Ultra", message])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

fn which(program: &str) -> Option<std::path::PathBuf> {
    let path = std::env::var("PATH").unwrap_or_default();
    for dir in path.split(':') {
        let candidate = std::path::Path::new(dir).join(program);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Splits a command line into arguments (single and double quotes).
fn split_args(line: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => current.push(c),
            None => match c {
                '\'' | '"' => quote = Some(c),
                c if c.is_whitespace() => {
                    if !current.is_empty() {
                        args.push(std::mem::take(&mut current));
                    }
                }
                c => current.push(c),
            },
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

/// Runs an external action detached (program / file / script / command).
fn run_external(action: &Action) {
    let mut command = match action {
        Action::Program(line) => {
            let args = split_args(line);
            if args.is_empty() {
                return;
            }
            let mut command = std::process::Command::new(&args[0]);
            command.args(&args[1..]);
            command
        }
        Action::File(path) => {
            let mut command = std::process::Command::new("xdg-open");
            command.arg(path);
            command
        }
        Action::Script(path) => {
            let mut command = std::process::Command::new("sh");
            command.arg(path);
            command
        }
        Action::Command(line) => {
            let mut command = std::process::Command::new("sh");
            command.arg("-c").arg(line);
            command
        }
        _ => return,
    };
    let _ = command
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .stdin(std::process::Stdio::null())
        .spawn();
}

/// Types a text as key events (US layout; letters, digits, space and
/// the common symbols - everything else is skipped with a note).
fn type_text(device: &mut UinputDevice, text: &str) {
    for c in text.chars() {
        let (code, shift) = match c {
            'a'..='z' => (c as u16 - 'a' as u16 + 30, false),
            'A'..='Z' => (c.to_ascii_lowercase() as u16 - 'a' as u16 + 30, true),
            '0'..='9' => (c as u16 - '0' as u16 + 2, false),
            ' ' => (57, false),
            '\n' | '\r' => (28, false),
            '\t' => (15, false),
            '!' => (2, true),
            '@' => (3, true),
            '#' => (4, true),
            '$' => (5, true),
            '%' => (6, true),
            '^' => (7, true),
            '&' => (8, true),
            '*' => (9, true),
            '(' => (10, true),
            ')' => (11, true),
            '-' => (12, false),
            '_' => (12, true),
            '=' => (13, false),
            '+' => (13, true),
            '[' => (26, false),
            '{' => (26, true),
            ']' => (27, false),
            '}' => (27, true),
            ';' => (39, false),
            ':' => (39, true),
            '\'' => (40, false),
            '"' => (40, true),
            '`' => (41, false),
            '~' => (41, true),
            '\\' => (43, false),
            '|' => (43, true),
            ',' => (51, false),
            '<' => (51, true),
            '.' => (52, false),
            '>' => (52, true),
            '/' => (53, false),
            '?' => (53, true),
            _ => (0, false),
        };
        if code == 0 {
            continue; // not typable with the base layout
        }
        let _ = device.key(42, shift); // leftshift
        let _ = device.key(code, true);
        let _ = device.flush();
        let _ = device.key(code, false);
        let _ = device.key(42, false);
        let _ = device.flush();
    }
}

/// The passthrough profile for "hardware default" (per-app policy).
fn hardware_profile(device_identity: &str, device_name: &str) -> Profile {
    let mut parts = device_identity.split(':');
    let vendor = u16::from_str_radix(parts.next().unwrap_or("0"), 16).unwrap_or(0);
    let product = u16::from_str_radix(parts.next().unwrap_or("0"), 16).unwrap_or(0);
    Profile::parse(&format!(
        "profile = hardware default\ndevice = {:04x}:{:04x} | {}\n",
        vendor, product, device_name
    ))
    .unwrap()
}

struct Worker {
    info: DeviceInfo,
    engine: Engine,
    device: EvdevDevice,
    output: UinputDevice,
    commands: Receiver<DeviceCommand>,
    shared: Arc<Shared>,
}

impl Worker {
    /// Looks a profile up in the shared store (by name, for this device).
    fn load_profile(&self, name: &str) -> Option<Profile> {
        let store = self.shared.store.lock().unwrap();
        store.find(&self.info.identity(), name).cloned()
    }

    fn apply_events(&mut self, events: Vec<OutputEvent>) {
        for event in events {
            match event {
                OutputEvent::Key(code, pressed) => {
                    let _ = self.output.key(code, pressed);
                    let _ = self.output.flush();
                }
                OutputEvent::Wheel(dir) => {
                    use kru_core::action::ScrollDir::*;
                    let (code, steps) = match dir {
                        Up => (8u16, 1i32),
                        Down => (8, -1),
                        Right => (6, 1),
                        Left => (6, -1),
                        Click => {
                            // A wheel click is a short middle button press.
                            let _ = self.output.key(274, true);
                            let _ = self.output.flush();
                            let _ = self.output.key(274, false);
                            let _ = self.output.flush();
                            continue;
                        }
                    };
                    let _ = self.output.wheel(code, steps);
                    let _ = self.output.flush();
                }
                OutputEvent::Text(text) => type_text(&mut self.output, &text),
                OutputEvent::Axis(axis, unit) => {
                    let _ = self.output.axis(axis, unit);
                    let _ = self.output.flush();
                }
                OutputEvent::RelScale(_factor) => {
                    // The worker reads engine.dpi_factor() for every
                    // relative event - nothing to apply here.
                }
                OutputEvent::Run(action) => run_external(&action),
                OutputEvent::SwitchProfile(name) => {
                    if let Some(profile) = self.load_profile(&name) {
                        let events = self.engine.switch_profile(profile);
                        {
                            let mut store = self.shared.store.lock().unwrap();
                            store.set_last_used(&self.info.identity(), &name);
                        }
                        self.apply_events(events);
                    } else {
                        notify(&format!(
                            "Profile \"{}\" was not found for device \"{}\".",
                            name, self.info.name
                        ));
                    }
                }
                OutputEvent::Notify(message) => notify(&message),
            }
        }
    }

    fn report_status(&self) {
        let status = DeviceStatus {
            path: self.info.path.clone(),
            name: self.info.name.clone(),
            identity: self.info.identity(),
            profile: self.engine.profile_name().to_string(),
            profile_count: {
                let store = self.shared.store.lock().unwrap();
                store.profiles_for(&self.info.identity()).len()
            },
            anti_lock: self.engine.profile.anti_lock,
            pointer_step: self.engine.dpi_step(),
        };
        let mut statuses = self.shared.statuses.lock().unwrap();
        // Replace the entry of this device path.
        statuses.retain(|s| s.path != status.path);
        statuses.push(status);
    }

    fn run(mut self) {
        // Take the device exclusively; on failure the worker ends
        // (the main loop reports the access problem once).
        if let Err(error) = self.device.grab() {
            notify(&format!("Cannot grab \"{}\": {}", self.info.name, error));
            return;
        }
        self.report_status();
        let mut last_poll = Instant::now();
        loop {
            if EXIT_REQUESTED.load(Ordering::SeqCst) {
                break;
            }
            // Commands from the GUI/CLI/main loop.
            match self.commands.try_recv() {
                Ok(DeviceCommand::Exit) | Err(TryRecvError::Disconnected) => break,
                Ok(DeviceCommand::SwitchProfile(name)) => {
                    if let Some(profile) = self.load_profile(&name) {
                        let events = self.engine.switch_profile(profile);
                        {
                            let mut store = self.shared.store.lock().unwrap();
                            store.set_last_used(&self.info.identity(), &name);
                        }
                        self.apply_events(events);
                    }
                }
                Ok(DeviceCommand::EnsureProfile(name)) => {
                    if self.engine.profile_name() != name {
                        let profile = if name == "hardware default" {
                            hardware_profile(&self.info.identity(), &self.info.name)
                        } else {
                            match self.load_profile(&name) {
                                Some(profile) => profile,
                                None => continue,
                            }
                        };
                        let events = self.engine.switch_profile(profile);
                        self.apply_events(events);
                    }
                }
                Ok(DeviceCommand::ToggleAntiLock) => {
                    let events = self.engine.toggle_anti_lock();
                    self.apply_events(events);
                    // Keep the file in sync with the toggle.
                    let identity = self.info.identity();
                    let name = self.engine.profile_name().to_string();
                    let anti_lock = self.engine.profile.anti_lock;
                    let mut store = self.shared.store.lock().unwrap();
                    if let Some(profile) = store.find(&identity, &name).cloned() {
                        let mut changed = profile;
                        changed.anti_lock = anti_lock;
                        let _ = store.save_profile(changed);
                    }
                }
                Ok(DeviceCommand::ReloadProfile) => {
                    let name = self.engine.profile_name().to_string();
                    if let Some(profile) = self.load_profile(&name) {
                        let events = self.engine.switch_profile(profile);
                        self.apply_events(events);
                    }
                }
                Err(TryRecvError::Empty) => {}
            }

            // Events of the physical device (25 ms poll = hold timers
            // stay precise; an idle device costs nothing).
            match self.device.read_events(25) {
                Ok(events) => {
                    for event in events {
                        self.on_raw_event(event);
                    }
                }
                Err(error) => {
                    // The device is gone (unplugged) - end the worker.
                    eprintln!("device {}: {}", self.info.path, error);
                    break;
                }
            }

            // Hold/combo thresholds.
            if last_poll.elapsed() >= Duration::from_millis(20) {
                last_poll = Instant::now();
                let events = self.engine.on_tick(now_ms());
                self.apply_events(events);
            }
            self.report_status();
        }

        // Exit behaviour: "restore" gives every key its standard
        // function back (engine releases, ungrab), "keep" leaves the
        // mapping state as it is (only the process ends).
        let settings = self.shared.store.lock().unwrap().settings.clone();
        if matches!(settings.exit_behaviour, kru_core::settings::ExitBehaviour::Restore) {
            let events = self.engine.release_everything();
            self.apply_events(events);
            self.device.ungrab();
        }
        let mut statuses = self.shared.statuses.lock().unwrap();
        statuses.retain(|s| s.path != self.info.path);
    }

    fn on_raw_event(&mut self, event: RawEvent) {
        match event.kind {
            0x01 => {
                // EV_KEY: value 1 press, 0 release, 2 auto-repeat.
                if event.value == 2 {
                    return; // the engine derives its own repeats
                }
                let events = self.engine.on_key(event.code, event.value == 1, now_ms());
                self.apply_events(events);
            }
            0x02 => {
                // EV_REL: mouse movement scaled by the pointer speed.
                if event.code == 0 || event.code == 1 {
                    // Only when the device is a pointer; the codes
                    // arrive one axis per event.
                    let factor = self.engine.dpi_factor();
                    let scaled = (event.value as f64 * factor).round() as i32;
                    let dx = if event.code == 0 { scaled } else { 0 };
                    let dy = if event.code == 1 { scaled } else { 0 };
                    let _ = self.output.relative(dx, dy);
                    let _ = self.output.flush();
                } else {
                    // Wheel of the physical device passes through.
                    let _ = self.output.wheel(event.code, event.value);
                    let _ = self.output.flush();
                }
            }
            0x03 => {
                // EV_ABS: analog stick/hat values pass through on the
                // same axis (clamped to the virtual range).
                if event.code <= 5 {
                    let clamped = event.value.clamp(-32767, 32767);
                    let _ = self.output.axis(event.code, clamped.signum() * clamped.abs().min(32767) / 32767);
                    let _ = self.output.flush();
                }
            }
            _ => {}
        }
    }
}

/// The process names of all running programs (per-app rules).
fn running_processes() -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.chars().all(|c| c.is_ascii_digit()) {
                if let Ok(comm) = std::fs::read_to_string(entry.path().join("comm")) {
                    names.push(comm.trim().to_ascii_lowercase());
                }
            }
        }
    }
    names
}

/// Runs the daemon. Returns the process exit code.
pub fn run_daemon() -> i32 {
    unsafe {
        signal(15, handle_signal as *const () as usize); // SIGTERM
        signal(2, handle_signal as *const () as usize); // SIGINT
    }
    if !crate::linux::input_access_ok() {
        eprintln!("{}", crate::linux::access_hint());
        return 1;
    }
    let (store, problems) = Store::load();
    for problem in &problems {
        eprintln!("profile problem: {}", problem);
    }
    let settings = store.settings.clone();
    let shared = Arc::new(Shared {
        store: Mutex::new(store),
        statuses: Mutex::new(Vec::new()),
    });

    // Control socket (GUI + CLI). A stale socket from a crashed run is
    // removed first; only one daemon per user makes sense.
    let socket = socket_path();
    let _ = std::fs::remove_file(&socket);
    let listener = match std::os::unix::net::UnixListener::bind(&socket) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("cannot open the control socket {}: {}", socket.display(), error);
            return 1;
        }
    };
    let _ = listener.set_nonblocking(true);

    let mut workers: HashMap<String, WorkerHandle> = HashMap::new();
    eprintln!(
        "Key Remapper Ultra daemon started ({} profiles, exit: {}).",
        shared.store.lock().unwrap().profiles.len(),
        settings.exit_behaviour.serialize()
    );

    // Per-app state: which ruled program is currently applied per device.
    let mut app_applied: HashMap<String, String> = HashMap::new();
    let mut since_last_scan = Duration::from_secs(10); // scan immediately once

    while !EXIT_REQUESTED.load(Ordering::SeqCst) {
        // ---- 1) device hotplug: start/stop workers ------------------
        let live = list_devices(false);
        let mut live_paths: Vec<String> = Vec::new();
        for device in &live {
            live_paths.push(device.path.clone());
            let identity = device.identity();
            let has_profiles = {
                let store = shared.store.lock().unwrap();
                !store.profiles_for(&identity).is_empty()
            };
            if !has_profiles || workers.contains_key(&device.path) {
                continue;
            }
            // Auto load: the LAST USED profile of this device product;
            // without one, the first profile; profiles match by product
            // (not by the plugged instance).
            let (name, profile) = {
                let store = shared.store.lock().unwrap();
                let last = store
                    .last_used
                    .get(&identity)
                    .cloned()
                    .filter(|name| store.find(&identity, name).is_some());
                match last {
                    Some(name) => (name.clone(), store.find(&identity, &name).cloned()),
                    None => {
                        let list = store.profiles_for(&identity);
                        match list.first() {
                            Some(profile) => (profile.name.clone(), Some((*profile).clone())),
                            None => (String::new(), None),
                        }
                    }
                }
            };
            let Some(profile) = profile else { continue };
            if let Ok(physical) = EvdevDevice::open(&device.path) {
                let name_for_vdev = format!("{} (remapped)", device.name);
                let vdev = match UinputDevice::create(&name_for_vdev, physical.info.id) {
                    Ok(vdev) => vdev,
                    Err(error) => {
                        eprintln!("cannot create the virtual device: {}", error);
                        continue;
                    }
                };
                let engine = Engine::new(profile);
                let (sender, receiver) = channel();
                let worker_shared = Arc::clone(&shared);
                let info = physical.info.clone();
                let handle = std::thread::Builder::new()
                    .name(format!("kru-{}", identity))
                    .spawn(move || {
                        let worker = Worker {
                            info,
                            engine,
                            device: physical,
                            output: vdev,
                            commands: receiver,
                            shared: worker_shared,
                        };
                        worker.run();
                    });
                if let Ok(join) = handle {
                    // Keep the thread alive: we detach by forgetting it.
                    std::mem::forget(join);
                    workers.insert(
                        device.path.clone(),
                        WorkerHandle {
                            sender,
                            status: DeviceStatus {
                                path: device.path.clone(),
                                name: device.name.clone(),
                                identity: identity.clone(),
                                profile: name,
                                profile_count: 0,
                                anti_lock: false,
                                pointer_step: 0,
                            },
                        },
                    );
                }
            }
        }
        for path in workers.keys().cloned().collect::<Vec<_>>() {
            if !live_paths.contains(&path) {
                if let Some(handle) = workers.remove(&path) {
                    let _ = handle.sender.send(DeviceCommand::Exit);
                }
                app_applied.remove(&path);
            }
        }

        // ---- 2) per-program profiles (every 2 s) --------------------
        if since_last_scan >= Duration::from_secs(2) {
            since_last_scan = Duration::from_secs(0);
            let processes = running_processes();
            let snapshot: Vec<(String, String)> = {
                let store = shared.store.lock().unwrap();
                let mut result = Vec::new();
                for (path, handle) in &workers {
                    let identity = handle.status.identity.clone();
                    let active = {
                        let statuses = shared.statuses.lock().unwrap();
                        statuses
                            .iter()
                            .find(|s| s.path == *path)
                            .map(|s| s.profile.clone())
                            .unwrap_or_default()
                    };
                    // The rules of the ACTIVE profile decide.
                    let rules = store
                        .find(&identity, &active)
                        .map(|p| (p.app_rules.clone(), active.clone()))
                        .or_else(|| {
                            store
                                .profiles_for(&identity)
                                .first()
                                .map(|p| (p.app_rules.clone(), p.name.clone()))
                        });
                    if let Some((rules, base)) = rules {
                        result.push((path.clone(), decide_app_profile(&rules, &processes, &base)));
                    }
                }
                result
            };
            for (path, desired) in snapshot {
                let changed = app_applied.get(&path).map(|current| current != &desired).unwrap_or(true);
                if !changed {
                    continue;
                }
                if let Some(handle) = workers.get(&path) {
                    if handle.sender.send(DeviceCommand::EnsureProfile(desired.clone())).is_ok() {
                        app_applied.insert(path, desired);
                    }
                }
            }
        }
        since_last_scan += Duration::from_millis(200);

        // ---- 3) control socket -------------------------------------
        while let Ok((stream, _)) = listener.accept() {
            let _ = stream.set_nonblocking(false);
            serve_connection(stream, Arc::clone(&shared), &workers);
            // Recheck exit requests that arrived via the socket.
            if EXIT_REQUESTED.load(Ordering::SeqCst) {
                break;
            }
        }

        std::thread::sleep(Duration::from_millis(200));
    }

    // ---- clean exit -----------------------------------------------
    for handle in workers.values() {
        let _ = handle.sender.send(DeviceCommand::Exit);
    }
    std::thread::sleep(Duration::from_millis(150));
    let _ = std::fs::remove_file(&socket);
    eprintln!("Key Remapper Ultra daemon stopped.");
    0
}

/// Which profile the per-app rules want for the current process list.
fn decide_app_profile(
    rules: &kru_core::apprules::AppRules,
    processes: &[String],
    base_profile: &str,
) -> String {
    for process in processes {
        if let Some(profile) = rules.profile_for(process) {
            return profile.to_string();
        }
    }
    use kru_core::apprules::DefaultPolicy::*;
    match &rules.default {
        Keep => base_profile.to_string(),
        Hardware => "hardware default".to_string(),
        Profile(name) => name.clone(), // falls back to Keep when missing
    }
}

/// Answers one command line; the answer ends with OK or ERR <text>.
fn serve_connection(
    mut stream: std::os::unix::net::UnixStream,
    shared: Arc<Shared>,
    workers: &HashMap<String, WorkerHandle>,
) {
    use std::io::{BufRead, BufReader, Write};
    let mut request = String::new();
    if BufReader::new(&mut stream).read_line(&mut request).is_err() {
        return;
    }
    let parts: Vec<String> = request.trim().split_whitespace().map(String::from).collect();
    let verb = parts.first().map(String::as_str).unwrap_or("");
    let mut answer = String::new();

    match verb {
        "STATUS" => {
            answer.push_str(&format!("version {}\n", kru_core::APP_VERSION));
            let statuses = shared.statuses.lock().unwrap().clone();
            answer.push_str(&format!("devices {}\n", statuses.len()));
            for status in statuses {
                answer.push_str(&format!(
                    "{}|{}|{}|{}|{}|{}|{}\n",
                    status.path, status.name, status.identity, status.profile,
                    status.profile_count, status.anti_lock, status.pointer_step
                ));
            }
        }
        "DEVICES" => {
            for device in list_devices(true) {
                answer.push_str(&format!(
                    "{}|{}|{}|{}|{}\n",
                    device.path, device.name, device.identity(),
                    if device.is_pointer { "pointer" } else { "keys" },
                    device.keys.len()
                ));
            }
        }
        "LISTKEYS" => {
            let identity = parts.get(1).map(String::as_str).unwrap_or("");
            for device in list_devices(true) {
                if device.identity() == identity {
                    for code in &device.keys {
                        answer.push_str(&format!("{}\n", kru_core::keys::key_name(*code)));
                    }
                }
            }
        }
        "PROFILES" => {
            let identity = parts.get(1).map(String::as_str).unwrap_or("");
            let store = shared.store.lock().unwrap();
            for profile in store.profiles_for(identity) {
                answer.push_str(&format!("{}\n", profile.name));
            }
        }
        "SWITCH" | "ANTIBLOCK" => {
            let identity = parts.get(1).map(String::as_str).unwrap_or("");
            if let Some(handle) = workers.values().find(|h| h.status.identity == identity) {
                let command = if verb == "SWITCH" {
                    parts.get(2).map(|name| DeviceCommand::SwitchProfile(name.clone()))
                } else {
                    parts.first().map(|_| DeviceCommand::ToggleAntiLock)
                };
                match command {
                    Some(command) => {
                        if handle.sender.send(command).is_err() {
                            answer.push_str(&format!("ERR device {} is not running\n", identity));
                        }
                    }
                    None => answer.push_str("ERR missing profile name\n"),
                }
            } else {
                answer.push_str(&format!("ERR no running device {}\n", identity));
            }
        }
        "RELOAD" => {
            let (store, problems) = Store::load();
            *shared.store.lock().unwrap() = store;
            for handle in workers.values() {
                let _ = handle.sender.send(DeviceCommand::ReloadProfile);
            }
            for problem in problems {
                answer.push_str(&format!("note {}\n", problem));
            }
        }
        "TEMPLATE" => {
            let identity = parts.get(1).map(String::as_str).unwrap_or("");
            let name = parts.get(2).cloned();
            let device = list_devices(true)
                .into_iter()
                .find(|d| d.identity() == identity);
            match device {
                Some(device) => {
                    let mut store = shared.store.lock().unwrap();
                    match store.make_template(&device, name) {
                        Ok(profile) => answer.push_str(&format!("{}\n", profile.name)),
                        Err(error) => answer.push_str(&format!("ERR {}\n", error)),
                    }
                }
                None => answer.push_str(&format!("ERR device {} not found\n", identity)),
            }
        }
        "EXIT" => {
            answer.push_str("OK\n");
            EXIT_REQUESTED.store(true, Ordering::SeqCst);
        }
        "" => answer.push_str("ERR empty request\n"),
        _ => answer.push_str(&format!("ERR unknown command {}\n", verb)),
    }
    if !answer.ends_with("OK\n") && !answer.contains("ERR") && verb != "EXIT" {
        answer.push_str("OK\n");
    }
    let _ = stream.write_all(answer.as_bytes());
    let _ = stream.flush();
}

/// One-shot helper for the CLI when the daemon is NOT running:
/// reads one device with details by identity (vendor:product) or path.
pub fn find_device(identity_or_path: &str) -> Option<DeviceInfo> {
    for device in list_devices(true) {
        if device.identity() == identity_or_path || device.path == identity_or_path {
            return Some(device);
        }
    }
    None
}
