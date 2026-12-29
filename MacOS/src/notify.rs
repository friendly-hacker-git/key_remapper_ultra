// Made with Open Code (AI) for the world
//! Silent notifications on macOS: NSUserNotification best effort (no
//! sound, no focus steal). On newer macOS versions the class may be
//! unavailable - then the notification is skipped silently, the tray
//! menu always shows the current state anyway.

use std::os::raw::c_char;
use crate::ffi::*;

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

/// Shows a short silent notification (title + text).
pub unsafe fn show(title: &str, text: &str) {
    let notification_class = cls("NSUserNotification");
    if notification_class.is_null() {
        return;
    }
    let notification = objc_msgSend(
        objc_msgSend(notification_class, sel("alloc")), sel("init"));
    if notification.is_null() {
        return;
    }
    objc_msgSend(notification, sel("setTitle:"), ns_string(title));
    objc_msgSend(
        notification, sel("setInformativeText:"), ns_string(text));
    let center = objc_msgSend(
        cls("NSUserNotificationCenter"), sel("defaultUserNotificationCenter"));
    if center.is_null() {
        objc_msgSend(notification, sel("release"));
        return;
    }
    objc_msgSend(center, sel("deliverNotification:"), notification);
    objc_msgSend(notification, sel("release"));
}
