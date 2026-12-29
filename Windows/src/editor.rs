// Made with Open Code (AI) for the world
//! The visual profile editor - the Windows twin of the Linux editor:
//! every key of the profile in a list, per key the alias, the press
//! action, the hold time and hold action, combination rules, general
//! settings (anti-lock, DPI steps) and per-app rules. Saving writes
//! the .txt profile and reloads the engine - no hand editing needed.

use crate::app::{self, App};
use crate::ffi::*;
use kru_core::action::{parse_key_list, Action};
use kru_core::keys::{self, KeyCode};
use kru_core::profile::{Behavior, ComboRule, Profile};

pub const CLASS: &str = "KRU_EDITOR";

/// What the app keeps of an open editor (one at a time).
pub struct EditorHandle {
    pub window: HWND,
}

// control ids
const ID_KEY_LIST: i32 = 600;
const ID_ALIAS: i32 = 610;
const ID_PRESS: i32 = 611;
const ID_HOLD_MS: i32 = 612;
const ID_HOLD: i32 = 613;
const ID_APPLY: i32 = 614;
const ID_CLEAR: i32 = 615;
const ID_COMBO_LIST: i32 = 620;
const ID_COMBO_KEYS: i32 = 621;
const ID_COMBO_ACTION: i32 = 622;
const ID_COMBO_ADD: i32 = 623;
const ID_COMBO_REMOVE: i32 = 624;
const ID_ANTILOCK: i32 = 630;
const ID_DPI: i32 = 631;
const ID_APPS: i32 = 640;
const ID_SAVE: i32 = 650;
const ID_STATUS: i32 = 651;
const ID_BRANDING: i32 = 652;

const GWLP_EDITOR: i32 = -21;

pub struct Editor {
    pub window: HWND,
    pub identity: String,
    pub profile: Profile,
    selected: Option<KeyCode>,
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn control(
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

unsafe fn read_text(handle: HWND) -> String {
    let len = GetWindowTextLengthW(handle);
    if len <= 0 {
        return String::new();
    }
    let mut buffer = vec![0u16; len as usize + 1];
    GetWindowTextW(handle, buffer.as_mut_ptr(), len + 1);
    app::from_wide(&buffer)
}

/// Opens the editor for one profile of one device.
pub unsafe fn open(application: &mut App, identity: &str, profile_name: &str) {
    // One editor at a time.
    if let Some(current) = application.editor.take() {
        if !current.window.is_null() {
            DestroyWindow(current.window);
        }
    }
    let Some(profile) = application.store.find(identity, profile_name).cloned()
    else { return };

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
    let title = to_wide(&format!("Edit profile: {}", profile_name));
    let window = CreateWindowExW(
        WS_EX_APPWINDOW,
        class.as_ptr(),
        title.as_ptr(),
        WS_OVERLAPPEDWINDOW,
        CW_USEDEFAULT, CW_USEDEFAULT, 900, 600,
        application.main_window,
        std::ptr::null_mut(),
        instance,
        std::ptr::null(),
    );
    if window.is_null() {
        return;
    }
    let editor = Editor {
        window,
        identity: identity.to_string(),
        profile,
        selected: None,
    };
    let boxed = Box::into_raw(Box::new(editor));
    SetWindowLongPtrW(window, GWLP_EDITOR, boxed as isize);

    build_ui(window);
    fill_key_list(window);
    fill_general(window);
    fill_apps(window);
    refresh_combo_list(window);

    ShowWindow(window, SW_SHOW);
    SetForegroundWindow(window);
    application.editor = Some(EditorHandle { window });
}

unsafe fn editor_of(window: HWND) -> Option<&'static mut Editor> {
    let pointer = GetWindowLongPtrW(window, GWLP_EDITOR) as *mut Editor;
    if pointer.is_null() {
        return None;
    }
    Some(&mut *pointer)
}

unsafe fn build_ui(window: HWND) {
    control(WINDOW_CLASS_STATIC,
            "Key - select one, edit it on the right", 0, 0,
            16, 10, 200, 20, window, 0);
    control(WINDOW_CLASS_LISTBOX, "",
            LBS_NOTIFY | WS_VSCROLL | LBS_NOINTEGRALHEIGHT,
            WS_EX_CLIENTEDGE,
            16, 32, 220, 420, window, ID_KEY_LIST);
    control(WINDOW_CLASS_BUTTON, "Edit profile", BS_GROUPBOX, 0,
            250, 8, 620, 150, window, 0);
    control(WINDOW_CLASS_STATIC, "Alias (own name):", 0, 0,
            260, 32, 140, 20, window, 0);
    control(WINDOW_CLASS_EDIT, "", 0, WS_EX_CLIENTEDGE,
            400, 30, 200, 22, window, ID_ALIAS);
    control(WINDOW_CLASS_STATIC, "Press action:", 0, 0,
            260, 62, 140, 20, window, 0);
    control(WINDOW_CLASS_EDIT, "", 0, WS_EX_CLIENTEDGE,
            400, 60, 200, 22, window, ID_PRESS);
    control(WINDOW_CLASS_STATIC, "Hold after ms:", 0, 0,
            260, 92, 140, 20, window, 0);
    control(WINDOW_CLASS_EDIT, "0", ES_NUMBER, WS_EX_CLIENTEDGE,
            400, 90, 80, 22, window, ID_HOLD_MS);
    control(WINDOW_CLASS_STATIC, "Hold action:", 0, 0,
            260, 122, 140, 20, window, 0);
    control(WINDOW_CLASS_EDIT, "", 0, WS_EX_CLIENTEDGE,
            400, 120, 200, 22, window, ID_HOLD);
    control(WINDOW_CLASS_BUTTON, "Apply to key", BS_PUSHBUTTON, 0,
            620, 60, 110, 24, window, ID_APPLY);
    control(WINDOW_CLASS_BUTTON, "Clear key", BS_PUSHBUTTON, 0,
            620, 92, 110, 24, window, ID_CLEAR);

    control(WINDOW_CLASS_STATIC,
            "Combinations (keys together, optional hold)", 0, 0,
            250, 168, 400, 20, window, 0);
    control(WINDOW_CLASS_LISTBOX, "",
            LBS_NOTIFY | WS_VSCROLL | LBS_NOINTEGRALHEIGHT,
            WS_EX_CLIENTEDGE,
            250, 190, 400, 120, window, ID_COMBO_LIST);
    control(WINDOW_CLASS_STATIC, "Keys:", 0, 0,
            660, 190, 40, 20, window, 0);
    control(WINDOW_CLASS_EDIT, "", 0, WS_EX_CLIENTEDGE,
            700, 188, 160, 22, window, ID_COMBO_KEYS);
    control(WINDOW_CLASS_STATIC, "Action:", 0, 0,
            660, 220, 40, 20, window, 0);
    control(WINDOW_CLASS_EDIT, "", 0, WS_EX_CLIENTEDGE,
            700, 218, 160, 22, window, ID_COMBO_ACTION);
    control(WINDOW_CLASS_BUTTON, "Add", BS_PUSHBUTTON, 0,
            700, 250, 78, 24, window, ID_COMBO_ADD);
    control(WINDOW_CLASS_BUTTON, "Remove", BS_PUSHBUTTON, 0,
            700, 280, 78, 24, window, ID_COMBO_REMOVE);

    control(WINDOW_CLASS_BUTTON, "General", BS_GROUPBOX, 0,
            250, 320, 620, 76, window, 0);
    control(WINDOW_CLASS_BUTTON, "Anti-lock (newest key wins)",
            BS_AUTOCHECKBOX, 0,
            260, 342, 260, 20, window, ID_ANTILOCK);
    control(WINDOW_CLASS_STATIC, "DPI steps:", 0, 0,
            540, 342, 70, 20, window, 0);
    control(WINDOW_CLASS_EDIT, "", 0, WS_EX_CLIENTEDGE,
            610, 340, 250, 22, window, ID_DPI);

    control(WINDOW_CLASS_STATIC,
            "Per app rules: one \"process = profile\" per line", 0, 0,
            250, 404, 400, 20, window, 0);
    control(WINDOW_CLASS_EDIT, "",
            ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN | WS_VSCROLL,
            WS_EX_CLIENTEDGE,
            250, 426, 400, 70, window, ID_APPS);

    control(WINDOW_CLASS_BUTTON, "Save profile", BS_PUSHBUTTON, 0,
            660, 530, 120, 26, window, ID_SAVE);
    control(WINDOW_CLASS_STATIC, "", 0, 0,
            16, 530, 600, 20, window, ID_STATUS);
    control(WINDOW_CLASS_STATIC,
            "Made with Open Code (AI) for the world", 0, 0,
            700, 534, 180, 14, window, ID_BRANDING);
}

/// The label of a key row: alias or plain name plus its behaviour.
fn key_label(profile: &Profile, code: KeyCode) -> String {
    let base = profile
        .aliases
        .get(&code)
        .cloned()
        .unwrap_or_else(|| keys::key_name(code));
    let behaviors = profile.key_rules.get(&code);
    let suffix = match behaviors {
        Some(list) if !list.is_empty() => {
            let parts: Vec<String> = list
                .iter()
                .map(|behavior| match behavior.hold_ms {
                    Some(ms) => format!("hold {}ms: {}",
                                        ms, behavior.action.label()),
                    None => behavior.action.label(),
                })
                .collect();
            format!(" - {}", parts.join(" ; "))
        }
        _ => String::new(),
    };
    format!("{}{}", base, suffix)
}

unsafe fn fill_key_list(window: HWND) {
    let editor = match editor_of(window) {
        Some(value) => value,
        None => return,
    };
    let list = GetDlgItem(window, ID_KEY_LIST);
    SendMessageW(list, LB_RESETCONTENT, 0, 0);
    let mut codes: Vec<KeyCode> = editor.profile.key_rules.keys().copied()
        .collect();
    codes.extend(editor.profile.aliases.keys().copied());
    for (name, _) in keys::KEY_TABLE {
        if let Some(code) = keys::key_code(name) {
            codes.push(code);
        }
    }
    codes.sort();
    codes.dedup();
    for code in codes.iter().copied() {
        let label = to_wide(&key_label(&editor.profile, code));
        SendMessageW(list, LB_ADDSTRING, 0, label.as_ptr() as LPARAM);
    }
    // store the codes parallel to the list rows
    let codes_ptr = Box::into_raw(Box::new(codes)) as isize;
    SetWindowLongPtrW(window, 8, codes_ptr);
}

unsafe fn codes_of(window: HWND) -> Option<&'static mut Vec<KeyCode>> {
    let pointer = GetWindowLongPtrW(window, 8) as *mut Vec<KeyCode>;
    if pointer.is_null() {
        return None;
    }
    Some(&mut *pointer)
}

unsafe fn fill_form(window: HWND, code: KeyCode) {
    let editor = match editor_of(window) {
        Some(value) => value,
        None => return,
    };
    editor.selected = Some(code);
    let alias = GetDlgItem(window, ID_ALIAS);
    set_text(alias, editor.profile.aliases.get(&code)
        .map(String::as_str).unwrap_or(""));
    let (press, hold, hold_ms) = match editor.profile.key_rules.get(&code) {
        Some(list) => {
            let mut press = String::new();
            let mut hold = String::new();
            let mut ms = 0;
            for behavior in list {
                match behavior.hold_ms {
                    Some(value) => {
                        hold = behavior.action.serialize();
                        ms = value as i64;
                    }
                    None => press = behavior.action.serialize(),
                }
            }
            (press, hold, ms)
        }
        None => (String::new(), String::new(), 0),
    };
    set_text(GetDlgItem(window, ID_PRESS), &press);
    set_text(GetDlgItem(window, ID_HOLD), &hold);
    set_text(GetDlgItem(window, ID_HOLD_MS), &hold_ms.to_string());
}

unsafe fn fill_general(window: HWND) {
    let editor = match editor_of(window) {
        Some(value) => value,
        None => return,
    };
    SendMessageW(GetDlgItem(window, ID_ANTILOCK), BM_SETCHECK,
                 if editor.profile.anti_lock { BST_CHECKED }
                 else { BST_UNCHECKED } as WPARAM, 0);
    let steps: Vec<String> = editor.profile.dpi_steps.iter()
        .map(|step| step.to_string()).collect();
    set_text(GetDlgItem(window, ID_DPI), &steps.join(","));
}

unsafe fn fill_apps(window: HWND) {
    let editor = match editor_of(window) {
        Some(value) => value,
        None => return,
    };
    let mut lines: Vec<String> = editor.profile.app_rules.rules.iter()
        .map(|(process, profile)| format!("{} = {}", process, profile))
        .collect();
    lines.insert(0, format!("default = {}",
        editor.profile.app_rules.default.serialize()));
    set_text(GetDlgItem(window, ID_APPS), &lines.join("\r\n"));
}

unsafe fn refresh_combo_list(window: HWND) {
    let editor = match editor_of(window) {
        Some(value) => value,
        None => return,
    };
    let list = GetDlgItem(window, ID_COMBO_LIST);
    SendMessageW(list, LB_RESETCONTENT, 0, 0);
    for rule in editor.profile.combo_rules.iter() {
        let names: Vec<String> = rule.keys.iter()
            .map(|code| keys::key_name(*code)).collect();
        let label = match rule.hold_ms {
            Some(ms) => format!("{} - hold {}ms: {}",
                                names.join("+"), ms, rule.action.label()),
            None => format!("{} - {}",
                            names.join("+"), rule.action.label()),
        };
        let wide = to_wide(&label);
        SendMessageW(list, LB_ADDSTRING, 0, wide.as_ptr() as LPARAM);
    }
}

unsafe extern "system" fn window_proc(
    window: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let notification = ((wparam >> 16) & 0xFFFF) as i32;
            on_command(window, id, notification);
            0
        }
        WM_DESTROY => {
            let pointer = GetWindowLongPtrW(window, GWLP_EDITOR) as *mut Editor;
            if !pointer.is_null() {
                drop(Box::from_raw(pointer));
                SetWindowLongPtrW(window, GWLP_EDITOR, 0);
            }
            let codes = GetWindowLongPtrW(window, 8) as *mut Vec<KeyCode>;
            if !codes.is_null() {
                drop(Box::from_raw(codes));
                SetWindowLongPtrW(window, 8, 0);
            }
            if let Some(application) = app::app() {
                application.editor = None;
            }
            0
        }
        _ => DefWindowProcW(window, message, wparam, lparam),
    }
}

unsafe fn on_command(window: HWND, id: i32, notification: i32) {
    if notification == LBN_SELCHANGE && id == ID_KEY_LIST {
        let list = GetDlgItem(window, ID_KEY_LIST);
        let position = SendMessageW(list, LB_GETCURSEL, 0, 0) as i32;
        if position >= 0 {
            let code = codes_of(window)
                .and_then(|codes| codes.get(position as usize).copied());
            if let Some(code) = code {
                fill_form(window, code);
            }
        }
        return;
    }
    if notification != BN_CLICKED {
        return;
    }
    match id {
        ID_APPLY => apply_key(window),
        ID_CLEAR => clear_key(window),
        ID_COMBO_ADD => add_combo(window),
        ID_COMBO_REMOVE => remove_combo(window),
        ID_SAVE => save(window),
        _ => {}
    }
}

unsafe fn status(window: HWND, text: &str) {
    set_text(GetDlgItem(window, ID_STATUS), text);
}

unsafe fn apply_key(window: HWND) {
    let editor = match editor_of(window) {
        Some(value) => value,
        None => return,
    };
    let Some(code) = editor.selected else {
        status(window, "Select a key on the left first.");
        return;
    };
    let alias = read_text(GetDlgItem(window, ID_ALIAS));
    let press = read_text(GetDlgItem(window, ID_PRESS));
    let hold = read_text(GetDlgItem(window, ID_HOLD));
    let hold_ms: u64 = read_text(GetDlgItem(window, ID_HOLD_MS))
        .trim().parse().unwrap_or(0);

    let mut behaviors: Vec<Behavior> = Vec::new();
    if !press.trim().is_empty() {
        match Action::parse(press.trim()) {
            Some(action) => behaviors.push(Behavior { hold_ms: None,
                                                      action }),
            None => {
                status(window, &format!(
                    "Press action unknown: {} (examples: key:b, \
                     combo:ctrl+w, text:hi, dpi:next)", press.trim()));
                return;
            }
        }
    }
    if !hold.trim().is_empty() {
        if hold_ms == 0 {
            status(window, "A hold action needs a hold time above 0 ms.");
            return;
        }
        match Action::parse(hold.trim()) {
            Some(action) => behaviors.push(
                Behavior { hold_ms: Some(hold_ms), action }),
            None => {
                status(window, &format!(
                    "Hold action unknown: {}", hold.trim()));
                return;
            }
        }
    }
    if behaviors.is_empty() {
        editor.profile.key_rules.remove(&code);
    } else {
        editor.profile.key_rules.insert(code, behaviors);
    }
    if alias.trim().is_empty() {
        editor.profile.aliases.remove(&code);
    } else {
        editor.profile.aliases.insert(code, alias.trim().to_string());
    }
    let position = SendMessageW(GetDlgItem(window, ID_KEY_LIST),
                                LB_GETCURSEL, 0, 0) as i32;
    fill_key_list(window);
    if position >= 0 {
        SendMessageW(GetDlgItem(window, ID_KEY_LIST), LB_SETCURSEL,
                     position as WPARAM, 0);
    }
    status(window, "Key updated (not saved yet).");
}

unsafe fn clear_key(window: HWND) {
    let editor = match editor_of(window) {
        Some(value) => value,
        None => return,
    };
    if let Some(code) = editor.selected {
        editor.profile.key_rules.remove(&code);
        fill_key_list(window);
        status(window, "Rules removed (not saved yet).");
    }
}

unsafe fn add_combo(window: HWND) {
    let editor = match editor_of(window) {
        Some(value) => value,
        None => return,
    };
    let keys_text = read_text(GetDlgItem(window, ID_COMBO_KEYS));
    let action_text = read_text(GetDlgItem(window, ID_COMBO_ACTION));
    let Some(codes) = parse_key_list(keys_text.trim()) else {
        status(window, "Unknown key names - example: leftctrl+g");
        return;
    };
    if codes.len() < 2 {
        status(window, "A combination needs at least two keys.");
        return;
    }
    let Some(action) = Action::parse(action_text.trim()) else {
        status(window, "Unknown action - example: key:f5 or profile:Media");
        return;
    };
    editor.profile.combo_rules.push(ComboRule {
        keys: codes,
        hold_ms: None,
        action,
    });
    refresh_combo_list(window);
    status(window, "Combination added (not saved yet).");
}

unsafe fn remove_combo(window: HWND) {
    let editor = match editor_of(window) {
        Some(value) => value,
        None => return,
    };
    let list = GetDlgItem(window, ID_COMBO_LIST);
    let position = SendMessageW(list, LB_GETCURSEL, 0, 0) as i32;
    if position >= 0 && (position as usize) < editor.profile.combo_rules.len()
    {
        editor.profile.combo_rules.remove(position as usize);
        refresh_combo_list(window);
        status(window, "Combination removed (not saved yet).");
    }
}

unsafe fn save(window: HWND) {
    // Read the general + per-app fields into the profile first.
    {
        let editor = match editor_of(window) {
            Some(value) => value,
            None => return,
        };
        editor.profile.anti_lock = SendMessageW(
            GetDlgItem(window, ID_ANTILOCK), BM_GETCHECK, 0, 0)
            == BST_CHECKED as LRESULT;
        let steps: Vec<u32> = read_text(GetDlgItem(window, ID_DPI))
            .split(',')
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        if !steps.is_empty() {
            editor.profile.dpi_steps = steps;
        }
        let mut rules: Vec<(String, String)> = Vec::new();
        for line in read_text(GetDlgItem(window, ID_APPS)).lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((left, right)) = line.split_once('=') else {
                continue;
            };
            let left = left.trim().to_ascii_lowercase();
            let right = right.trim().to_string();
            if left == "default" {
                editor.profile.app_rules.default =
                    kru_core::apprules::DefaultPolicy::parse(&right)
                        .unwrap_or(kru_core::apprules::DefaultPolicy::Keep);
            } else {
                rules.push((left, right));
            }
        }
        editor.profile.app_rules.rules = rules;
    }

    let (identity, profile, text) = {
        let editor = editor_of(window).unwrap();
        (editor.identity.clone(), editor.profile.clone(),
         editor.profile.serialize())
    };
    let application = match app::app() {
        Some(value) => value,
        None => return,
    };
    match application.store.save_profile(profile.clone()) {
        Ok(()) => {
            application.switch_profile(&identity, &profile.name);
            if !application.main_window.is_null() {
                crate::gui::refresh(application.main_window);
            }
            status(window, "Saved - the engine reloaded the profile.");
        }
        Err(error) => status(window, &format!("Save failed: {}", error)),
    }
    let _ = text;
}