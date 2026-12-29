// Made with Open Code (AI) for the world
//! Every macOS C declaration this program needs - hand written, no
//! external crates. Only the plain C ABI of the system frameworks is
//! used (CoreGraphics events, IOKit HID, CoreFoundation, and the
//! Objective-C runtime for the menu bar tray and notifications).
//!
//! Accessibility permission (System Settings > Privacy & Security >
//! Accessibility) replaces administrator rights: a CGEventTap that
//! filters events needs it - one click for the user, no sudo.

#![allow(non_snake_case, non_camel_case_types, dead_code,
         non_upper_case_globals)]  // Apple API naming kept on purpose

use std::os::raw::{c_char, c_double, c_int, c_long, c_ulong, c_void};

pub type Boolean = c_unsigned_char;
pub type c_unsigned_char = u8;

pub type CFAllocatorRef = *const c_void;
pub type CFStringRef = *const c_void;
pub type CFArrayRef = *const c_void;
pub type CFMutableArrayRef = *mut c_void;
pub type CFRunLoopRef = *const c_void;
pub type CFRunLoopSourceRef = *const c_void;
pub type CFRunLoopTimerRef = *const c_void;
pub type CFRunLoopTimerContext = c_void;
pub type CFAbsoluteTime = c_double;
pub type CFIndex = c_long;
pub type CFTimeInterval = c_double;
pub type IOOptionBits = u32;
pub type IOReturn = kern_return_t;
pub type kern_return_t = c_int;
pub type mach_port_t = c_uint_m;
pub type c_uint_m = u32;

pub type CGEventRef = *mut c_void;
pub type CGEventTapRef = *mut c_void;
pub type CGEventSourceRef = *const c_void;
pub type CGEventField = u32;
pub type CGEventTapLocation = u32;
pub type CGEventTapOptions = u32;
pub type CGEventTapPlacement = u32;
pub type CGEventType = u32;
pub type CGScrollEventUnit = u32;
pub type CGMouseButton = u32;
pub type CGEventFilterMouseSubEvents = u64;
pub type CGEventMask = u64;

pub type id = *mut c_void;
pub type SEL = *const c_void;
pub type Class = *const c_void;
pub type IMP = Option<unsafe extern "C" fn(id, SEL, ...) -> id>;
pub type IOHIDManagerRef = *mut c_void;
pub type IOHIDDeviceRef = *mut c_void;
pub type IOHIDValueRef = *mut c_void;

// --------------------------------------------------------- CGEventType
pub const kCGEventNull: CGEventType = 0;
pub const kCGEventLeftMouseDown: CGEventType = 1;
pub const kCGEventLeftMouseUp: CGEventType = 2;
pub const kCGEventRightMouseDown: CGEventType = 3;
pub const kCGEventRightMouseUp: CGEventType = 4;
pub const kCGEventMouseMoved: CGEventType = 5;
pub const kCGEventLeftMouseDragged: CGEventType = 6;
pub const kCGEventRightMouseDragged: CGEventType = 7;
pub const kCGEventOtherMouseDown: CGEventType = 25;
pub const kCGEventOtherMouseUp: CGEventType = 26;
pub const kCGEventOtherMouseDragged: CGEventType = 27;
pub const kCGEventScrollWheel: CGEventType = 22;
pub const kCGEventKeyDown: CGEventType = 10;
pub const kCGEventKeyUp: CGEventType = 11;
pub const kCGEventFlagsChanged: CGEventType = 12;
pub const kCGEventTapDisabledByTimeout: CGEventType = 33;
pub const kCGEventTapDisabledByUserInput: CGEventType = 32;

// -------------------------------------------------------- CGEventField
pub const kCGKeyboardEventKeycode: CGEventField = 9;
pub const kCGMouseEventButtonNumber: CGEventField = 1;
pub const kCGScrollWheelEventDeltaAxis1: CGEventField = 11;
pub const kCGScrollWheelEventDeltaAxis2: CGEventField = 13;
pub const kCGEventSourceUnixProcessID: CGEventField = 41;
pub const kCGMouseEventDeltaX: CGEventField = 41;
pub const kCGMouseEventDeltaY: CGEventField = 42;

pub const kCGEventFlagMaskAlternate: u64 = 0x0008_0000;
pub const kCGEventFlagMaskCommand: u64 = 0x0001_0000;
pub const kCGEventFlagMaskControl: u64 = 0x0010_0000;
pub const kCGEventFlagMaskShift: u64 = 0x0002_0000;

pub const kCGSessionEventTap: CGEventTapLocation = 1;
pub const kCGHeadInsertEventTap: CGEventTapPlacement = 0;
pub const kCGEventTapOptionDefault: CGEventTapOptions = 0;
pub const kCGEventTapOptionListenOnly: CGEventTapOptions = 1;

pub const kCGScrollEventUnitPixel: CGScrollEventUnit = 0;
pub const kCGScrollEventUnitLine: CGScrollEventUnit = 1;

// ------------------------------------------------------------- IOKit
pub const kIOHIDOptionsTypeNone: IOOptionBits = 0;
pub const kIOHIDDeviceInterfaceID: &[u8] = b"IOHIDDeviceInterfaceID\0";

// --------------------------------------------------------------- objc
pub const NSVariableStatusItemLength: c_double = -1.0;

#[repr(C)]
pub struct CGPoint {
    pub x: c_double,
    pub y: c_double,
}

#[repr(C)]
pub struct CFRunLoopTimerContextS {
    pub version: CFIndex,
    pub info: *mut c_void,
    pub retain: Option<unsafe extern "C" fn(*const c_void) -> *const c_void>,
    pub release: Option<unsafe extern "C" fn(*const c_void)>,
    pub copy_description: Option<unsafe extern "C" fn(*const c_void) -> CFStringRef>,
}

// =================================================================
// CoreFoundation / CoreGraphics / IOKit / objc
// =================================================================
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    pub fn CGEventTapCreate(
        tap: CGEventTapLocation,
        place: CGEventTapPlacement,
        options: CGEventTapOptions,
        events_of_interest: CGEventMask,
        callback: CGEventTapCallBack,
        user_info: *mut c_void,
    ) -> CGEventTapRef;
    pub fn CGEventTapEnable(tap: CGEventTapRef, enable: Boolean);
    pub fn CGEventCreateKeyboardEvent(
        source: CGEventSourceRef,
        virtual_key: u16,
        key_down: Boolean,
    ) -> CGEventRef;
    pub fn CGEventCreateScrollWheelEvent2(
        source: CGEventSourceRef,
        unit: CGScrollEventUnit,
        wheel_count: u32,
        wheel1: i32,
        wheel2: i32,
        wheel3: i32,
    ) -> CGEventRef;
    pub fn CGEventCreateMouseEvent(
        source: CGEventSourceRef,
        mouse_type: CGEventType,
        mouse_position: CGPoint,
        mouse_button: CGMouseButton,
    ) -> CGEventRef;
    pub fn CGEventPost(tap: CGEventTapLocation, event: CGEventRef);
    pub fn CGEventGetIntegerValueField(
        event: CGEventRef,
        field: CGEventField,
    ) -> i64;
    pub fn CGEventSetIntegerValueField(
        event: CGEventRef,
        field: CGEventField,
        value: i64,
    );
    pub fn CGEventGetDoubleValueField(
        event: CGEventRef,
        field: CGEventField,
    ) -> c_double;
    pub fn CGEventSetDoubleValueField(
        event: CGEventRef,
        field: CGEventField,
        value: c_double,
    );
    pub fn CGEventGetFlags(event: CGEventRef) -> u64;
    pub fn CGEventSetFlags(event: CGEventRef, flags: u64);
    pub fn CGEventKeyboardSetUnicodeString(
        event: CGEventRef,
        length: c_ulong,
        string: *const u16,
    );
    pub fn CGEventSourceCreate(state_id: u32) -> CGEventSourceRef;
    pub fn CGEventSourceGetUserData(source: CGEventSourceRef) -> i64;
    pub fn CGEventGetSource(event: CGEventRef) -> CGEventSourceRef;
    pub fn CGEventTapGetEventSource(tap: CGEventTapRef) -> CGEventSourceRef;
    pub fn CGEventRetain(event: CGEventRef) -> CGEventRef;
    pub fn CGEventRelease(event: CGEventRef);
    pub fn CGEventSetSource(event: CGEventRef, source: CGEventSourceRef);
}

pub type CGEventTapCallBack = Option<
    unsafe extern "C" fn(
        proxy: *mut c_void,
        type_: CGEventType,
        event: CGEventRef,
        user_info: *mut c_void,
    ) -> CGEventRef,
>;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    pub fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    pub fn CFRunLoopGetMain() -> CFRunLoopRef;
    pub fn CFRunLoopRun();
    pub fn CFRunLoopStop(rl: CFRunLoopRef);
    pub fn CFRunLoopAddSource(
        rl: CFRunLoopRef,
        source: CFRunLoopSourceRef,
        mode: CFStringRef,
    );
    pub fn CFRunLoopAddTimer(
        rl: CFRunLoopRef,
        timer: CFRunLoopTimerRef,
        mode: CFStringRef,
    );
    pub fn CFRunLoopSourceCreate(
        allocator: CFAllocatorRef,
        order: CFIndex,
        context: *mut c_void,
    ) -> CFRunLoopSourceRef;
    pub fn CFRunLoopTimerCreate(
        allocator: CFAllocatorRef,
        fire_time: CFAbsoluteTime,
        interval: CFTimeInterval,
        flags: u64,
        order: CFIndex,
        call_out: CFRunLoopTimerCallBack,
        context: *const CFRunLoopTimerContextS,
    ) -> CFRunLoopTimerRef;
    pub fn CFRunLoopWakeUp(rl: CFRunLoopRef);
    pub fn CFStringCreateWithCString(
        alloc: CFAllocatorRef,
        c_str: *const c_char,
        encoding: u32,
    ) -> CFStringRef;
    pub fn CFArrayGetCount(array: CFArrayRef) -> CFIndex;
    pub fn CFArrayGetValueAtIndex(array: CFArrayRef, idx: CFIndex) -> *const c_void;
    pub fn CFRelease(cf: *const c_void);
    pub fn CFRunLoopTimerInvalidate(timer: CFRunLoopTimerRef);
    pub fn CFRunLoopContainsSource(
        rl: CFRunLoopRef,
        source: CFRunLoopSourceRef,
        mode: CFStringRef,
    ) -> Boolean;
}

pub type CFRunLoopTimerCallBack =
    Option<unsafe extern "C" fn(timer: CFRunLoopTimerRef, info: *mut c_void)>;

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    pub fn IOHIDManagerCreate(
        allocator: CFAllocatorRef,
        options: IOOptionBits,
    ) -> IOHIDManagerRef;
    pub fn IOHIDManagerOpen(
        manager: IOHIDManagerRef,
        options: IOOptionBits,
    ) -> IOReturn;
    pub fn IOHIDManagerClose(manager: IOHIDManagerRef, options: IOOptionBits) -> IOReturn;
    pub fn IOHIDManagerSetDeviceMatchingMultiple(
        manager: IOHIDManagerRef,
        matching: CFMutableArrayRef,
    ) -> IOReturn;
    pub fn IOHIDManagerSetDeviceMatching(
        manager: IOHIDManagerRef,
        matching: *const c_void,
    ) -> IOReturn;
    pub fn IOHIDManagerRegisterInputValueCallback(
        manager: IOHIDManagerRef,
        callback: IOHIDValueCallback,
        context: *mut c_void,
    );
    pub fn IOHIDManagerCopyDevices(manager: IOHIDManagerRef) -> CFArrayRef;
    pub fn IOHIDDeviceGetProperty(
        device: IOHIDDeviceRef,
        key: CFStringRef,
    ) -> *const c_void;
    pub fn IOHIDDeviceRegisterInputValueCallback(
        device: IOHIDDeviceRef,
        callback: IOHIDValueCallback,
        context: *mut c_void,
    );
    pub fn IOHIDManagerRegisterDeviceMatchingCallback(
        manager: IOHIDManagerRef,
        callback: IOHIDDeviceCallback,
        context: *mut c_void,
    );
    pub fn IOHIDManagerScheduleWithRunLoop(
        manager: IOHIDManagerRef,
        rl: CFRunLoopRef,
        mode: CFStringRef,
    );
    pub fn IOHIDDeviceScheduleWithRunLoop(
        device: IOHIDDeviceRef,
        rl: CFRunLoopRef,
        mode: CFStringRef,
    );
    pub fn IOHIDValueGetIntegerValue(value: IOHIDValueRef) -> i64;
    pub fn IOHIDValueGetLength(value: IOHIDValueRef) -> CFIndex;
    pub fn IOHIDValueGetBytePtr(value: IOHIDValueRef) -> *const u8;
}

pub type IOHIDValueCallback = Option<
    unsafe extern "C" fn(
        context: *mut c_void,
        result: IOReturn,
        sender: *mut c_void,
        value: IOHIDValueRef,
    ),
>;
pub type IOHIDDeviceCallback = Option<
    unsafe extern "C" fn(
        context: *mut c_void,
        result: IOReturn,
        sender: *mut c_void,
        device: IOHIDDeviceRef,
    ),
>;

#[link(name = "objc", kind = "framework")]
extern "C" {
    pub fn objc_getClass(name: *const c_char) -> Class;
    pub fn objc_allocateClassPair(
        superclass: Class,
        name: *const c_char,
        extra_bytes: usize,
    ) -> Class;
    pub fn objc_registerClassPair(cls: Class);
    pub fn class_addMethod(
        cls: Class,
        name: SEL,
        imp: IMP,
        types: *const c_char,
    ) -> Boolean;
    pub fn sel_registerName(name: *const c_char) -> SEL;
    pub fn objc_msgSend(receiver: id, selector: SEL, ...) -> id;
    pub fn objc_msgSend_bool(receiver: id, selector: SEL, ...) -> Boolean;
    pub fn objc_msgSend_double(receiver: id, selector: SEL, ...) -> c_double;
}

// Convenience: class lookup + selector lookup from Rust strings.
pub unsafe fn cls(name: &str) -> id {
    let mut buffer = name.as_bytes().to_vec();
    buffer.push(0);
    objc_getClass(buffer.as_ptr() as *const c_char) as id
}

pub unsafe fn sel(name: &str) -> SEL {
    let mut buffer = name.as_bytes().to_vec();
    buffer.push(0);
    sel_registerName(buffer.as_ptr() as *const c_char)
}
