// Made with Open Code (AI) for the world
//! The macOS menu bar tray: NSStatusItem with a menu per device
//! (profile quick switch with check marks), "Open profiles folder",
//! "Stop the remapper" and "Quit". Quitting happens ONLY here (the
//! project rule of every port). Pure Objective-C runtime messaging -
//! the callback class is created dynamically with class_addMethod.

use crate::app;
use std::os::raw::c_char;
use crate::ffi::*;

static mut ITEM: id = std::ptr::null_mut();
static mut MENU: id = std::ptr::null_mut();
static mut TARGET: id = std::ptr::null_mut();

unsafe fn ns_string(text: &str) -> id {
    let class = cls("NSString");
    let mut bytes = text.as_bytes().to_vec();
    bytes.push(0);
    objc_msgSend(
        class,
        sel("stringWithUTF8String:"),
        bytes.as_ptr() as *const c_char,
    )
}

/// The tray target class - its methods are the Rust callbacks.
unsafe fn make_target() -> id {
    if !TARGET.is_null() {
        return TARGET;
    }
    let name = b"KruTrayTarget\0";
    let new_class: id = match cls("KruTrayTarget") {
        existing if !existing.is_null() => existing,
        _ => {
            let superclass = cls("NSObject");
            let created = objc_allocateClassPair(
                superclass, name.as_ptr() as *const c_char, 0)
                as Class as id;
            if created.is_null() {
                return std::ptr::null_mut();
            }
            let signature = b"v@:\0" as *const u8 as *const c_char;
            type VariadicIMP = unsafe extern "C" fn(id, SEL, ...) -> id;
            let wrap = |imp: unsafe extern "C" fn(id, SEL, id)| -> IMP {
                Some(std::mem::transmute::<
                    unsafe extern "C" fn(id, SEL, id), VariadicIMP,
                >(imp))
            };
            class_addMethod(created, sel("onOpen:"),
                            wrap(on_open), signature);
            class_addMethod(created, sel("onProfile:"),
                            wrap(on_profile), signature);
            class_addMethod(created, sel("onStop:"),
                            wrap(on_stop), signature);
            objc_registerClassPair(created);
            created
        }
    };
    let target = objc_msgSend(new_class, sel("new"));
    objc_msgSend(target, sel("retain"));
    TARGET = target;
    target
}

unsafe extern "C" fn on_open(_self: id, _cmd: SEL, _sender: id) {
    // Opens the profiles folder in Finder (the .txt files ARE the
    // editor content on this port - see README).
    let folder = app::profile_dir_string();
    let url = ns_string(&format!("file://{}", folder));
    let workspace = objc_msgSend(cls("NSWorkspace"), sel("sharedWorkspace"));
    objc_msgSend(workspace, sel("openURL:"), url);
}

unsafe extern "C" fn on_profile(_self: id, _cmd: SEL, sender: id) {
    // The tag carries device index * 100 + profile index.
    let tag = objc_msgSend(sender, sel("tag")) as isize;
    let device_index = (tag / 100) as usize;
    let profile_index = (tag % 100) as usize;
    app::switch_by_index(device_index, profile_index);
}

unsafe extern "C" fn on_stop(_self: id, _cmd: SEL, _sender: id) {
    app::request_quit();
}

/// Builds (or rebuilds) the whole tray menu from the current state.
pub unsafe fn rebuild() {
    let state = match app::state() {
        Some(value) => value,
        None => return,
    };

    if ITEM.is_null() {
        let status_bar =
            objc_msgSend(cls("NSStatusBar"), sel("systemStatusBar"));
        if status_bar.is_null() {
            return;
        }
        let item = objc_msgSend(
            status_bar, sel("statusItemWithLength:"), -1.0f64);
        if item.is_null() {
            return;
        }
        objc_msgSend(item, sel("retain"));
        ITEM = item;
        let title = ns_string("KRU");
        objc_msgSend(item, sel("setTitle:"), title);
    }

    let target = make_target();
    if target.is_null() {
        return;
    }
    if !MENU.is_null() {
        objc_msgSend(MENU, sel("release"));
    }
    let menu = objc_msgSend(
        objc_msgSend(cls("NSMenu"), sel("alloc")), sel("init"));
    if menu.is_null() {
        return;
    }
    objc_msgSend(menu, sel("retain"));
    MENU = menu;

    // Snapshot: (identity, name, profiles, active)
    let mut snapshot: Vec<(String, String, Vec<String>, String)> = Vec::new();
    for (identity, device) in state.devices.iter() {
        let profiles: Vec<String> = app::store_ref()
            .profiles_for(identity)
            .iter()
            .map(|profile| profile.name.clone())
            .collect();
        let active = state
            .engines
            .get(identity)
            .map(|engine| engine.profile_name().to_string())
            .unwrap_or_default();
        snapshot.push((
            identity.clone(),
            device.name.clone(),
            profiles,
            active,
        ));
    }

    if snapshot.is_empty() {
        let title = ns_string("No device is being remapped");
        let item = objc_msgSend(
            objc_msgSend(cls("NSMenuItem"), sel("alloc")),
            sel("initWithTitle:action:keyEquivalent:"),
            title,
            sel("") as *const std::os::raw::c_void,
            sel("") as *const std::os::raw::c_void,
        );
        objc_msgSend(item, sel("setEnabled:"), 0u64);
        objc_msgSend(menu, sel("addItem:"), item);
    }

    for (device_index, (_identity, name, profiles, active))
        in snapshot.iter().enumerate()
    {
        // Device submenu with its profiles.
        let submenu = objc_msgSend(
            objc_msgSend(cls("NSMenu"), sel("alloc")), sel("init"));
        for (profile_index, profile) in profiles.iter().enumerate() {
            let title = ns_string(profile);
            let item = objc_msgSend(
                objc_msgSend(cls("NSMenuItem"), sel("alloc")),
                sel("initWithTitle:action:keyEquivalent:"),
                title,
                sel("onProfile:"),
                sel("") as *const std::os::raw::c_void,
            );
            objc_msgSend(item, sel("setTarget:"), target);
            objc_msgSend(item, sel("setTag:"),
                         (device_index * 100 + profile_index) as isize);
            let state_value: isize =
                if profile.eq_ignore_ascii_case(active) { 1 } else { 0 };
            objc_msgSend(item, sel("setState:"), state_value);
            objc_msgSend(submenu, sel("addItem:"), item);
        }
        // The device entry with the submenu attached.
        let title = ns_string(name);
        let device_item = objc_msgSend(
            objc_msgSend(cls("NSMenuItem"), sel("alloc")),
            sel("initWithTitle:action:keyEquivalent:"),
            title,
            sel("") as *const std::os::raw::c_void,
            sel("") as *const std::os::raw::c_void,
        );
        objc_msgSend(device_item, sel("setSubmenu:"), submenu);
        objc_msgSend(menu, sel("addItem:"), device_item);
    }

    // Separator + fixed entries.
    let separator = objc_msgSend(cls("NSMenuItem"), sel("separatorItem"));
    objc_msgSend(menu, sel("addItem:"), separator);
    for (title, action) in [
        ("Open profiles folder", "onOpen:"),
        ("Stop the remapper", "onStop:"),
    ] {
        let item = objc_msgSend(
            objc_msgSend(cls("NSMenuItem"), sel("alloc")),
            sel("initWithTitle:action:keyEquivalent:"),
            title,
            sel(action),
            sel("") as *const std::os::raw::c_void,
        );
        objc_msgSend(item, sel("setTarget:"), target);
        objc_msgSend(menu, sel("addItem:"), item);
    }

    objc_msgSend(ITEM, sel("setMenu:"), menu);
}
