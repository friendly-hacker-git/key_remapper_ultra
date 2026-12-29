// Made with Open Code (AI) for the world
//! The Windows system tray: Shell_NotifyIcon icon with a menu per
//! device (profile quick switch with check marks), "Open remapper",
//! "Stop the remapper" and "Quit". Quitting happens ONLY here (closing
//! the window just hides it - the same rule as the Linux version).
//! Balloon notifications are silent and short (3 s request).



use crate::ffi::*;

pub const TRAY_ID: UINT = 1;

/// Menu command ids (returned by TrackPopupMenuEx with TPM_RETURNCMD).
pub const CMD_OPEN: usize = 1;
pub const CMD_STOP: usize = 2;
pub const CMD_QUIT: usize = 3;
/// Profile switch: 1000 + device index * 100 + profile index.
pub const CMD_PROFILE_BASE: usize = 1000;
pub const DEVICE_STRIDE: usize = 100;

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Adds the icon to the tray (call once after window creation).
pub unsafe fn add(state_window: HWND) -> bool {
    let mut data = zeroed_icondata(state_window);
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = crate::input::TRAY_CALLBACK;
    data.hIcon = load_icon();
    let tip = to_wide("Key Remapper Ultra");
    data.szTip[..tip.len().min(127)]
        .copy_from_slice(&tip[..tip.len().min(127)]);
    Shell_NotifyIconW(NIM_ADD, &mut data) == TRUE
}

/// Removes the icon (quit path).
pub unsafe fn remove(state_window: HWND) {
    let mut data = zeroed_icondata(state_window);
    let _ = Shell_NotifyIconW(NIM_DELETE, &mut data);
}

/// Silent short balloon message (used by the engine's Notify output).
pub unsafe fn balloon(state_window: HWND, title: &str, text: &str) {
    let mut data = zeroed_icondata(state_window);
    data.uFlags = NIF_INFO;
    data.dwInfoFlags = NIIF_NONE | NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME;
    data.uVersion = 3000; // requested timeout (the system may extend it)
    let title_w = to_wide(title);
    let text_w = to_wide(text);
    data.szInfoTitle[..title_w.len().min(63)]
        .copy_from_slice(&title_w[..title_w.len().min(63)]);
    data.szInfo[..text_w.len().min(255)]
        .copy_from_slice(&text_w[..text_w.len().min(255)]);
    let _ = Shell_NotifyIconW(NIM_MODIFY, &mut data);
}

unsafe fn zeroed_icondata(window: HWND) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = std::mem::zeroed();
    data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as DWORD;
    data.hWnd = window;
    data.uID = TRAY_ID;
    data
}

/// Loads the program icon from the exe folder, standard icon fallback.
unsafe fn load_icon() -> HICON {
    let mut path = [0u16; 520];
    let len = crate::app::exe_dir_wide(&mut path);
    if len > 0 && len + 14 < path.len() as i32 {
        let name = to_wide("kru-icon.ico");
        for (index, unit) in name.iter().enumerate() {
            path[len as usize + index] = *unit;
        }
        let icon = LoadImageW(
            std::ptr::null_mut(),
            path.as_ptr(),
            1, // IMAGE_ICON
            0,
            0,
            0x0010, // LR_LOADFROMFILE
        );
        if !icon.is_null() {
            return icon;
        }
    }
    LoadIconW(std::ptr::null_mut(), 32512 as *const WCHAR) // IDI_APPLICATION
}

// LoadImageW lives in user32 too - declared here to keep ffi.rs small.
extern "system" {
    fn LoadImageW(
        hInstance: HINSTANCE,
        lpName: *const WCHAR,
        uType: UINT,
        cxDesired: i32,
        cyDesired: i32,
        fuLoad: UINT,
    ) -> HANDLE;
}

/// Builds and opens the tray menu, returns the chosen command
/// (0 = dismissed). One submenu per device with its profiles.
pub unsafe fn open_menu(
    state_window: HWND,
    devices: &[(String, String, Vec<String>, String)],
) -> usize {
    // devices: (identity, name, profile names, active profile)
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return 0;
    }
    if devices.is_empty() {
        let label = to_wide("No device is being remapped");
        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, label.as_ptr());
    }
    for (index, (_identity, name, profiles, active)) in devices.iter().enumerate() {
        let device_menu = CreatePopupMenu();
        if device_menu.is_null() {
            continue;
        }
        for (profile_index, profile) in profiles.iter().enumerate() {
            let label = to_wide(profile);
            let mut flags = MF_STRING;
            if profile == active {
                flags |= MF_CHECKED;
            }
            AppendMenuW(
                device_menu,
                flags,
                CMD_PROFILE_BASE + index * DEVICE_STRIDE + profile_index,
                label.as_ptr(),
            );
        }
        let label = to_wide(name);
        AppendMenuW(menu, MF_STRING | MF_POPUP,
                    device_menu as usize, label.as_ptr());
    }
    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
    let open = to_wide("Open remapper");
    AppendMenuW(menu, MF_STRING, CMD_OPEN, open.as_ptr());
    let stop = to_wide("Stop the remapper");
    AppendMenuW(menu, MF_STRING, CMD_STOP, stop.as_ptr());
    let quit = to_wide("Quit");
    AppendMenuW(menu, MF_STRING, CMD_QUIT, quit.as_ptr());

    let mut point = POINT { x: 0, y: 0 };
    GetCursorPos(&mut point);
    SetForegroundWindow(state_window);
    let command = TrackPopupMenuEx(
        menu,
        TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
        point.x,
        point.y,
        state_window,
        std::ptr::null(),
    ) as usize;
    DestroyMenu(menu);
    command
}

/// Helper used by app.rs to keep the icon tip fresh (device count).
pub unsafe fn set_tip(state_window: HWND, tip: &str) {
    let mut data = zeroed_icondata(state_window);
    data.uFlags = NIF_TIP;
    let wide = to_wide(tip);
    data.szTip[..wide.len().min(127)]
        .copy_from_slice(&wide[..wide.len().min(127)]);
    let _ = Shell_NotifyIconW(NIM_MODIFY, &mut data);
}
