// Made with Open Code (AI) for the world
//! The main window: one row per device (name, profile dropdown,
//! anti-lock toggle, pointer step, edit button) plus template,
//! export/import, exit behaviour and the autostart switch. Closing
//! the window only HIDES it - the program is controlled from the
//! tray (project rule, same as the Linux version).

use crate::app::{self, App};
use crate::ffi::*;

pub const CLASS: &str = "KRU_MAIN_WINDOW";

// control ids
pub const ID_COMBO_BASE: i32 = 100;     // + device index
pub const ID_ANTILOCK_BASE: i32 = 200;  // + device index
pub const ID_DPI_BASE: i32 = 300;       // + device index (static)
pub const ID_EDIT_BASE: i32 = 400;      // + device index
pub const ID_DEVICE_PICK: i32 = 450;
pub const ID_TEMPLATE: i32 = 500;
pub const ID_EXPORT: i32 = 501;
pub const ID_IMPORT: i32 = 502;
pub const ID_STOP: i32 = 503;
pub const ID_EXIT_RESTORE: i32 = 510;
pub const ID_EXIT_KEEP: i32 = 511;
pub const ID_AUTOSTART: i32 = 512;
pub const ID_STATUS: i32 = 520;
pub const ID_BRANDING: i32 = 521;

const ROW_HEIGHT: i32 = 34;
const ROW_TOP: i32 = 66;

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn create_control(
    class: &str,
    text: &str,
    style: DWORD,
    ex_style: DWORD,
    x: i32, y: i32, w: i32, h: i32,
    parent: HWND,
    id: i32,
) -> HWND {
    let class_w = to_wide(class);
    let text_w = to_wide(text);
    let handle = CreateWindowExW(
        ex_style,
        class_w.as_ptr(),
        text_w.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x, y, w, h,
        parent,
        id as HMENU,
        app::exe_instance(),
        std::ptr::null(),
    );
    if !handle.is_null() {
        let font = GetStockObject(DEFAULT_GUI_FONT as i32);
        SendMessageW(handle, WM_SETFONT, font as WPARAM, 1 as LPARAM);
    }
    handle
}

unsafe fn set_text(handle: HWND, text: &str) {
    let wide = to_wide(text);
    SetWindowTextW(handle, wide.as_ptr());
}

pub unsafe fn read_text(handle: HWND) -> String {
    let len = GetWindowTextLengthW(handle);
    if len <= 0 {
        return String::new();
    }
    let mut buffer = vec![0u16; len as usize + 1];
    GetWindowTextW(handle, buffer.as_mut_ptr(), len + 1);
    app::from_wide(&buffer)
}

/// Creates the (hidden) main window.
pub unsafe fn create(application: &mut App) {
    let instance = app::exe_instance();
    let class = to_wide(CLASS);
    let wc = WNDCLASSW {
        style: 0,
        lpfnWndProc: Some(window_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: LoadIconW(std::ptr::null_mut(), 32512 as *const WCHAR),
        hCursor: LoadCursorW(std::ptr::null_mut(), 32512 as *const WCHAR),
        hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
        lpszMenuName: std::ptr::null(),
        lpszClassName: class.as_ptr(),
    };
    RegisterClassW(&wc);

    let title = to_wide("Key Remapper Ultra");
    let window = CreateWindowExW(
        WS_EX_APPWINDOW,
        class.as_ptr(),
        title.as_ptr(),
        WS_OVERLAPPEDWINDOW & !WS_VISIBLE,
        CW_USEDEFAULT, CW_USEDEFAULT, 780, 560,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        instance,
        std::ptr::null(),
    );
    application.main_window = window;
    if window.is_null() {
        return;
    }
    build_static_controls(window);
    refresh(window);
}

/// Shows the window (tray "Open remapper") and refreshes everything.
pub unsafe fn open_or_refresh(application: &mut App) {
    let window = application.main_window;
    if window.is_null() {
        return;
    }
    refresh(window);
    ShowWindow(window, SW_SHOW);
    SetForegroundWindow(window);
}

/// Header, buttons, settings rows - everything around the device rows.
unsafe fn build_static_controls(window: HWND) {
    let header = "Key Remapper Ultra\r\nProfile based key remapping - \
                  the daemon does the work, this window steers it.";
    create_control(WINDOW_CLASS_STATIC, header, 0, 0,
                   16, 12, 700, 40, window, 0);

    let picker_label = create_control(WINDOW_CLASS_STATIC, "Device:", 0, 0,
                                      16, 30 + 26, 44, 20, window, 0);
    let _ = picker_label;
    create_control(WINDOW_CLASS_COMBOBOX, "", CBS_DROPDOWNLIST, 0,
                   62, 26 + 26, 180, 300, window, ID_DEVICE_PICK);
    create_control(WINDOW_CLASS_BUTTON, "New profile from device",
                   BS_PUSHBUTTON, 0, 250, 24 + 26, 170, 26, window,
                   ID_TEMPLATE);
    create_control(WINDOW_CLASS_BUTTON, "Export profiles",
                   BS_PUSHBUTTON, 0, 428, 24 + 26, 110, 26, window,
                   ID_EXPORT);
    create_control(WINDOW_CLASS_BUTTON, "Import profiles",
                   BS_PUSHBUTTON, 0, 544, 24 + 26, 110, 26, window,
                   ID_IMPORT);
    create_control(WINDOW_CLASS_BUTTON, "Stop the remapper",
                   BS_PUSHBUTTON, 0, 660 - 128, 24 + 26 + 34, 130, 26,
                   window, ID_STOP);

    let exit_group = create_control(WINDOW_CLASS_BUTTON, "On exit:",
                                    BS_GROUPBOX, 0, 16, 428, 300, 70,
                                    window, 0);
    let _ = exit_group;
    create_control(WINDOW_CLASS_BUTTON,
                   "restore all standard functions",
                   BS_AUTORADIOBUTTON | WS_TABSTOP, 0,
                   28, 452, 260, 20, window, ID_EXIT_RESTORE);
    create_control(WINDOW_CLASS_BUTTON,
                   "keep the current mapping",
                   BS_AUTORADIOBUTTON, 0,
                   28, 474, 260, 20, window, ID_EXIT_KEEP);
    create_control(WINDOW_CLASS_BUTTON, "Start with Windows (this user)",
                   BS_AUTOCHECKBOX | WS_TABSTOP, 0,
                   336, 428 + 22, 300, 20, window, ID_AUTOSTART);

    create_control(WINDOW_CLASS_STATIC, "", 0, 0,
                   16, 508, 700, 20, window, ID_STATUS);
    create_control(WINDOW_CLASS_STATIC,
                   "Made with Open Code (AI) for the world", 0, 0,
                   520, 536, 240, 14, window, ID_BRANDING);
}

/// Rebuilds the device rows (called when the device set changes) and
/// refreshes combo selections, toggles and labels.
pub unsafe fn refresh(window: HWND) {
    let application = match app::app() {
        Some(value) => value,
        None => return,
    };

    // Device picker + rows: destroy and recreate only when the device
    // set changed (avoids flicker on the 2 second refresh).
    let row_count = application.devices.len();
    let stored = GetWindowLongPtrW(window, 0) as usize; // index 0 = count
    if stored != row_count {
        for index in 0..stored {
            for base in [ID_COMBO_BASE, ID_ANTILOCK_BASE, ID_DPI_BASE,
                         ID_EDIT_BASE] {
                let handle = GetDlgItem(window, base + index as i32);
                if !handle.is_null() {
                    DestroyWindow(handle);
                }
            }
        }
        let identities: Vec<String> =
            application.devices.keys().cloned().collect();
        for (index, identity) in identities.iter().enumerate() {
            let device = &application.devices[identity];
            let top = ROW_TOP + index as i32 * ROW_HEIGHT;
            let label = format!("{}\n{}", device.name, identity);
            create_control(WINDOW_CLASS_STATIC, &label, 0, 0,
                           16, top, 220, 30, window, 0);
            create_control(WINDOW_CLASS_COMBOBOX, "", CBS_DROPDOWNLIST, 0,
                           240, top, 150, 300, window,
                           ID_COMBO_BASE + index as i32);
            create_control(WINDOW_CLASS_BUTTON, "Anti-lock",
                           BS_AUTOCHECKBOX, 0,
                           398, top + 3, 90, 22, window,
                           ID_ANTILOCK_BASE + index as i32);
            create_control(WINDOW_CLASS_STATIC, "", 0, 0,
                           494, top + 3, 70, 22, window,
                           ID_DPI_BASE + index as i32);
            create_control(WINDOW_CLASS_BUTTON, "Edit profile",
                           BS_PUSHBUTTON, 0,
                           570, top, 110, 24, window,
                           ID_EDIT_BASE + index as i32);
        }
        // device picker (template target)
        let picker = GetDlgItem(window, ID_DEVICE_PICK);
        if !picker.is_null() {
            SendMessageW(picker, CB_RESETCONTENT, 0, 0);
            for device in application.devices.values() {
                let wide = to_wide(&device.name);
                SendMessageW(picker, CB_ADDSTRING, 0,
                             wide.as_ptr() as LPARAM);
            }
            if row_count > 0 {
                SendMessageW(picker, CB_SETCURSEL, 0, 0);
            }
        }
        SetWindowLongPtrW(window, 0, row_count as isize);
    }

    // Fill the per device controls with current state.
    let identities: Vec<String> = application.devices.keys().cloned().collect();
    let mut mapped = 0;
    for (index, identity) in identities.iter().enumerate() {
        let profiles: Vec<String> = application
            .store
            .profiles_for(identity)
            .iter()
            .map(|profile| profile.name.clone())
            .collect();
        let active = application
            .state
            .engines
            .get(identity)
            .map(|engine| {
                (engine.profile_name().to_string(),
                 engine.dpi_step(),
                 engine.profile.anti_lock)
            });
        let combo = GetDlgItem(window, ID_COMBO_BASE + index as i32);
        if !combo.is_null() {
            SendMessageW(combo, CB_RESETCONTENT, 0, 0);
            let mut selected: i32 = -1;
            for (position, name) in profiles.iter().enumerate() {
                let wide = to_wide(name);
                SendMessageW(combo, CB_ADDSTRING, 0,
                             wide.as_ptr() as LPARAM);
                if let Some((current, _, _)) = active.as_ref() {
                    if current.eq_ignore_ascii_case(name) {
                        selected = position as i32;
                    }
                }
            }
            if selected < 0 && !profiles.is_empty() {
                selected = 0;
            }
            SendMessageW(combo, CB_SETCURSEL, selected as WPARAM, 0);
        }
        let anti_lock = GetDlgItem(window, ID_ANTILOCK_BASE + index as i32);
        if !anti_lock.is_null() {
            let checked = active.as_ref()
                .map(|(_, _, lock)| *lock)
                .unwrap_or(false);
            SendMessageW(anti_lock, BM_SETCHECK,
                         if checked { BST_CHECKED } else { BST_UNCHECKED }
                             as WPARAM, 0);
        }
        let dpi = GetDlgItem(window, ID_DPI_BASE + index as i32);
        if !dpi.is_null() {
            let text = active.as_ref()
                .map(|(_, step, _)| format!("{} dpi", step))
                .unwrap_or_default();
            set_text(dpi, &text);
        }
        if active.is_some() {
            mapped += 1;
        }
    }

    // Settings + status + autostart.
    let restore = GetDlgItem(window, ID_EXIT_RESTORE);
    let keep = GetDlgItem(window, ID_EXIT_KEEP);
    let behaviour_keep = application.store.settings.exit_behaviour
        == kru_core::settings::ExitBehaviour::Keep;
    if !restore.is_null() {
        SendMessageW(restore, BM_SETCHECK,
                     if behaviour_keep { BST_UNCHECKED } else { BST_CHECKED }
                         as WPARAM, 0);
    }
    if !keep.is_null() {
        SendMessageW(keep, BM_SETCHECK,
                     if behaviour_keep { BST_CHECKED } else { BST_UNCHECKED }
                         as WPARAM, 0);
    }
    let autostart = GetDlgItem(window, ID_AUTOSTART);
    if !autostart.is_null() {
        let on = autostart_enabled();
        SendMessageW(autostart, BM_SETCHECK,
                     if on { BST_CHECKED } else { BST_UNCHECKED } as WPARAM,
                     0);
    }
    let status = GetDlgItem(window, ID_STATUS);
    if !status.is_null() {
        set_text(status, &format!(
            "{} device(s) present, {} remapped - closing this window \
             changes nothing (the tray icon is the control).",
            application.devices.len(), mapped));
    }
}

unsafe fn autostart_enabled() -> bool {
    let mut path = [0u16; 520];
    let len = app::exe_path_wide(&mut path);
    if len <= 0 {
        return false;
    }
    let value = read_run_value();
    let exe = app::from_wide(&path[..len as usize]);
    value.map(|stored| stored.eq_ignore_ascii_case(&exe)).unwrap_or(false)
}

unsafe fn set_autostart(enable: bool) {
    let mut path = [0u16; 520];
    let len = app::exe_path_wide(&mut path);
    if len <= 0 {
        return;
    }
    let exe = to_wide(&app::from_wide(&path[..len as usize]));
    let sub_key = to_wide(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let name = to_wide("KeyRemapperUltra");
    let mut key: HANDLE = std::ptr::null_mut();
    if RegOpenKeyExW(HKEY_CURRENT_USER, sub_key.as_ptr(), 0,
                     KEY_SET_VALUE, &mut key) != 0 {
        return;
    }
    if enable {
        RegSetValueExW(
            key,
            name.as_ptr(),
            0,
            REG_SZ,
            exe.as_ptr() as *const u8,
            (exe.len() * 2) as DWORD,
        );
    } else {
        RegDeleteValueW(key, name.as_ptr());
    }
    RegCloseKey(key);
}

unsafe fn read_run_value() -> Option<String> {
    let sub_key = to_wide(
        "Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let name = to_wide("KeyRemapperUltra");
    let mut key: HANDLE = std::ptr::null_mut();
    if RegOpenKeyExW(HKEY_CURRENT_USER, sub_key.as_ptr(), 0,
                     KEY_SET_VALUE | 0x0001, // KEY_QUERY_VALUE
                     &mut key) != 0 {
        return None;
    }
    let mut buffer = [0u8; 1040];
    let mut size = buffer.len() as DWORD;
    let ok = RegQueryValueExW(key, name.as_ptr(), std::ptr::null(),
                              std::ptr::null_mut(),
                              buffer.as_mut_ptr(), &mut size);
    RegCloseKey(key);
    if ok != 0 {
        return None;
    }
    let units: Vec<u16> = buffer[..size as usize]
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .take_while(|&unit| unit != 0)
        .collect();
    Some(app::from_wide(&units))
}

/// The device rows area grows with the device count - window body.
unsafe extern "system" fn window_proc(
    window: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_CLOSE => {
            // Project rule: closing only hides - the tray quits.
            ShowWindow(window, SW_HIDE);
            0
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let notification = ((wparam >> 16) & 0xFFFF) as i32;
            on_command(window, id, notification);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(window, message, wparam, lparam),
    }
}

unsafe fn on_command(window: HWND, id: i32, notification: i32) {
    let application = match app::app() {
        Some(value) => value,
        None => return,
    };
    let identities: Vec<String> = application.devices.keys().cloned().collect();

    if notification == CBN_SELCHANGE && id >= ID_COMBO_BASE
        && (id as usize) < ID_COMBO_BASE as usize + identities.len() {
        let index = id - ID_COMBO_BASE;
        let combo = GetDlgItem(window, id);
        let position = SendMessageW(combo, CB_GETCURSEL, 0, 0) as i32;
        if position < 0 {
            return;
        }
        let mut buffer = [0u16; 128];
        let length = SendMessageW(combo, CB_GETLBTEXTLEN,
                                  position as WPARAM, 0) as usize;
        let usable = length.min(buffer.len() - 1);
        SendMessageW(combo, CB_GETLBTEXT, position as WPARAM,
                     buffer.as_mut_ptr() as LPARAM);
        let _ = usable;
        let profile = app::from_wide(&buffer);
        if let Some(identity) = identities.get(index as usize) {
            let identity = identity.clone();
            application.switch_profile(&identity, &profile);
            refresh(window);
        }
        return;
    }

    if notification == BN_CLICKED && id >= ID_ANTILOCK_BASE
        && (id as usize) < ID_ANTILOCK_BASE as usize + identities.len() {
        let index = id - ID_ANTILOCK_BASE;
        let identity = match identities.get(index as usize) {
            Some(value) => value.clone(),
            None => return,
        };
        let Some(mut engine) = application.state.engines.remove(&identity)
        else { return };
        let events = engine.toggle_anti_lock();
        application.state.engines.insert(identity, engine);
        crate::app::execute(&mut application.state, &events);
        refresh(window);
        return;
    }

    if notification == BN_CLICKED && id >= ID_EDIT_BASE
        && (id as usize) < ID_EDIT_BASE as usize + identities.len() {
        let index = id - ID_EDIT_BASE;
        if let Some(identity) = identities.get(index as usize) {
            let identity = identity.clone();
            let profile = application
                .state
                .engines
                .get(&identity)
                .map(|engine| engine.profile_name().to_string());
            if let Some(profile) = profile {
                crate::editor::open(application, &identity, &profile);
            } else {
                crate::app::tray_message(application,
                    "This device has no profile yet - create one with \
                     \"New profile from device\" first.");
            }
        }
        return;
    }

    if notification == BN_CLICKED {
        match id {
            ID_TEMPLATE => {
                let picker = GetDlgItem(window, ID_DEVICE_PICK);
                let position = SendMessageW(picker, CB_GETCURSEL, 0, 0)
                    as i32;
                if position < 0 || identities.is_empty() {
                    return;
                }
                let pick = if position as usize >= identities.len() {
                    identities.len() - 1
                } else {
                    position as usize
                };
                let identity = identities[pick].clone();
                let device = application.devices.get(&identity).cloned();
                if let Some(device) = device {
                    match application.store.make_template(&device, None) {
                        Ok(profile) => {
                            let name = profile.name.clone();
                            application.switch_profile(&identity, &name);
                            refresh(window);
                        }
                        Err(error) => {
                            crate::app::tray_message(application, &error);
                        }
                    }
                }
            }
            ID_EXPORT => {
                let target = export_dir();
                match application.store.export_all(&target) {
                    Ok(count) => crate::app::tray_message(application,
                        &format!("{} profile(s) exported to {}",
                                 count, target)),
                    Err(error) => crate::app::tray_message(application,
                        &error),
                }
            }
            ID_IMPORT => {
                let source = export_dir();
                match application.store.import_all(&source) {
                    Ok(count) => {
                        application.refresh_devices();
                        refresh(window);
                        crate::app::tray_message(application,
                            &format!("{} profile(s) imported from {}",
                                     count, source));
                    }
                    Err(error) => crate::app::tray_message(application,
                        &error),
                }
            }
            ID_STOP => application.quit(),
            ID_EXIT_RESTORE | ID_EXIT_KEEP => {
                application.store.settings.exit_behaviour =
                    if id == ID_EXIT_KEEP {
                        kru_core::settings::ExitBehaviour::Keep
                    } else {
                        kru_core::settings::ExitBehaviour::Restore
                    };
                let _ = application.store.save_settings();
                refresh(window);
            }
            ID_AUTOSTART => {
                let checkbox = GetDlgItem(window, ID_AUTOSTART);
                let checked = SendMessageW(checkbox, BM_GETCHECK, 0, 0)
                    == BST_CHECKED as LRESULT;
                set_autostart(checked);
            }
            _ => {}
        }
    }
}

/// Fixed import/export folder (kept simple on purpose, see README).
fn export_dir() -> String {
    let base = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("APPDATA"))
        .unwrap_or_else(|_| ".".to_string());
    format!("{}\\Documents\\key-remapper-ultra", base)
}
