// Made with Open Code (AI) for the world
//! Every Win32 declaration this program needs - hand written, no
//! external crates. Only the plain C ABI of the system DLLs is used.
//!
//! Everything here runs WITHOUT administrator rights: low level hooks
//! and SendInput are per-session APIs, raw input is registered per
//! window. (Blocking a single device like the Linux uinput grab does
//! requires a kernel driver on Windows - see README, chapter Limits.)

#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;

pub type HANDLE = *mut c_void;
pub type HWND = HANDLE;
pub type HHOOK = HANDLE;
pub type HMENU = HANDLE;
pub type HICON = HANDLE;
pub type HINSTANCE = HANDLE;
pub type HBRUSH = HANDLE;
pub type HFONT = HANDLE;
pub type HDC = HANDLE;
pub type HRAWINPUT = HANDLE;
pub type ATOM = u16;
pub type DWORD = u32;
pub type WORD = u16;
pub type UINT = u32;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type BOOL = i32;
pub type COLORREF = u32;
pub type WCHAR = u16;
pub type LONG = i32;

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

pub const WM_DESTROY: UINT = 0x0002;
pub const WM_CLOSE: UINT = 0x0010;
pub const WM_COMMAND: UINT = 0x0111;
pub const WM_TIMER: UINT = 0x0113;
pub const WM_INPUT: UINT = 0x00FF;
pub const WM_APP: UINT = 0x8000;
pub const WM_SETFONT: UINT = 0x0030;
pub const WM_GETTEXTLENGTH: UINT = 0x000E;
pub const WM_SETTEXT: UINT = 0x000C;
pub const WM_SETREDRAW: UINT = 0x000B;
pub const WM_QUIT: UINT = 0x0012;
pub const WM_SIZE: UINT = 0x0005;
pub const WM_PAINT: UINT = 0x000F;
pub const WM_ERASEBKGND: UINT = 0x0014;
pub const WM_SETCURSOR: UINT = 0x0020;
pub const WM_ACTIVATE: UINT = 0x0006;
pub const WM_SETICON: UINT = 0x0080;
pub const WM_NOTIFY: UINT = 0x004E;

// ---------------------------------------------------------------- window
pub const WS_OVERLAPPEDWINDOW: DWORD = 0x00CF_0000;
pub const WS_CAPTION: DWORD = 0x00C0_0000;
pub const WS_SYSMENU: DWORD = 0x0008_0000;
pub const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
pub const WS_VISIBLE: DWORD = 0x1000_0000;
pub const WS_CHILD: DWORD = 0x4000_0000;
pub const WS_TABSTOP: DWORD = 0x0001_0000;
pub const WS_VSCROLL: DWORD = 0x0020_0000;
pub const WS_HSCROLL: DWORD = 0x0010_0000;
pub const WS_BORDER: DWORD = 0x0080_0000;
pub const WS_EX_APPWINDOW: DWORD = 0x0004_0000;
pub const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;

pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;
pub const SW_SHOWNOACTIVATE: i32 = 4;

pub const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;

pub const COLOR_WINDOW: i32 = 5;
pub const COLOR_BTNFACE: i32 = 15;

// ------------------------------------------------------------ controls
pub const WINDOW_CLASS_EDIT: &str = "EDIT";
pub const WINDOW_CLASS_BUTTON: &str = "BUTTON";
pub const WINDOW_CLASS_STATIC: &str = "STATIC";
pub const WINDOW_CLASS_LISTBOX: &str = "LISTBOX";
pub const WINDOW_CLASS_COMBOBOX: &str = "COMBOBOX";
pub const WINDOW_CLASS_SCROLLBAR: &str = "SCROLLBAR";

pub const BS_PUSHBUTTON: DWORD = 0x0000_0000;
pub const BS_CHECKBOX: DWORD = 0x0000_0002;
pub const BS_AUTOCHECKBOX: DWORD = 0x0000_0003;
pub const BS_RADIOBUTTON: DWORD = 0x0000_0009;
pub const BS_GROUPBOX: DWORD = 0x0000_0007;
pub const BS_AUTORADIOBUTTON: DWORD = 0x0000_0009;
pub const WS_EX_CLIENTEDGE: DWORD = 0x0000_0200;

pub const ES_MULTILINE: DWORD = 0x0004;
pub const ES_AUTOVSCROLL: DWORD = 0x0040;
pub const ES_WANTRETURN: DWORD = 0x1000;
pub const ES_NUMBER: DWORD = 0x2000;
pub const ES_READONLY: DWORD = 0x0800;

pub const CBS_DROPDOWNLIST: DWORD = 0x0003;
pub const CBS_DROPDOWN: DWORD = 0x0002;
pub const CBS_SORT: DWORD = 0x0100;
pub const CBS_HASSTRINGS: DWORD = 0x0200;

pub const LBS_NOTIFY: DWORD = 0x0001;
pub const LBS_SORT: DWORD = 0x0002;
pub const LBS_NOINTEGRALHEIGHT: DWORD = 0x0100;
pub const LBS_MULTIPLESEL: DWORD = 0x0008;

pub const LB_ADDSTRING: UINT = 0x0180;
pub const LB_DELETESTRING: UINT = 0x0182;
pub const LB_GETCOUNT: UINT = 0x018B;
pub const LB_GETCURSEL: UINT = 0x0188;
pub const LB_SETCURSEL: UINT = 0x0186;
pub const LB_GETTEXT: UINT = 0x0189;
pub const LB_GETTEXTLEN: UINT = 0x018A;
pub const LB_RESETCONTENT: UINT = 0x0184;
pub const LB_FINDSTRINGEXACT: UINT = 0x01A2;

pub const CB_ADDSTRING: UINT = 0x0143;
pub const CB_RESETCONTENT: UINT = 0x014B;
pub const CB_GETCURSEL: UINT = 0x0147;
pub const CB_SETCURSEL: UINT = 0x014E;
pub const CB_GETLBTEXT: UINT = 0x0148;
pub const CB_GETLBTEXTLEN: UINT = 0x0149;
pub const CB_GETCOUNT: UINT = 0x0146;

pub const BM_GETCHECK: UINT = 0x00F0;
pub const BM_SETCHECK: UINT = 0x00F1;
pub const BST_CHECKED: i32 = 1;
pub const BST_UNCHECKED: i32 = 0;

pub const BN_CLICKED: i32 = 0;
pub const EN_CHANGE: i32 = 0x300;
pub const LBN_SELCHANGE: i32 = 1;
pub const CBN_SELCHANGE: i32 = 1;

pub const WM_USER: UINT = 0x0400;

pub const SWP_NOMOVE: UINT = 0x0002;
pub const SWP_NOSIZE: UINT = 0x0001;
pub const SWP_NOZORDER: UINT = 0x0004;
pub const SWP_FRAMECHANGED: UINT = 0x0020;

pub const SC_CLOSE: UINT = 0xF060;
pub const WM_SYSCOMMAND: UINT = 0x0112;

// ------------------------------------------------------------ messages
pub const WM_SETICON_SMALL: UINT = 0x0080;

// ---------------------------------------------------------- raw input
pub const RIM_TYPEMOUSE: DWORD = 0;
pub const RIM_TYPEKEYBOARD: DWORD = 1;
pub const RIM_TYPEHID: DWORD = 2;

pub const RID_INPUT: DWORD = 0x1000_0010;
pub const RIDI_DEVICENAME: DWORD = 0x2000_0007;
pub const RIDI_DEVICEINFO: DWORD = 0x2000_000b;

pub const RIDEV_INPUTSINK: DWORD = 0x0000_0100;

pub const RI_MOUSE_LEFT_BUTTON_DOWN: u16 = 0x0001;
pub const RI_MOUSE_LEFT_BUTTON_UP: u16 = 0x0002;
pub const RI_MOUSE_RIGHT_BUTTON_DOWN: u16 = 0x0004;
pub const RI_MOUSE_RIGHT_BUTTON_UP: u16 = 0x0008;
pub const RI_MOUSE_MIDDLE_BUTTON_DOWN: u16 = 0x0010;
pub const RI_MOUSE_MIDDLE_BUTTON_UP: u16 = 0x0020;
pub const RI_MOUSE_BUTTON_4_DOWN: u16 = 0x0040;
pub const RI_MOUSE_BUTTON_4_UP: u16 = 0x0080;
pub const RI_MOUSE_BUTTON_5_DOWN: u16 = 0x0100;
pub const RI_MOUSE_BUTTON_5_UP: u16 = 0x0200;
pub const RI_MOUSE_WHEEL: u16 = 0x0800;

pub const RI_KEY_MAKE: u16 = 0;
pub const RI_KEY_BREAK: u16 = 1;
pub const RI_KEY_E0: u16 = 2;
pub const RI_KEY_E1: u16 = 4;

#[repr(C)]
pub struct RAWINPUTDEVICE {
    pub usUsagePage: u16,
    pub usUsage: u16,
    pub dwFlags: DWORD,
    pub hwndTarget: HWND,
}

#[repr(C)]
pub struct RAWINPUTHEADER {
    pub dwType: DWORD,
    pub dwSize: DWORD,
    pub hDevice: HANDLE,
    pub wParam: WPARAM,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWMOUSE {
    pub usFlags: u16,
    pub ulButtons: u32,
    pub ulRawButtons: u32,
    pub lLastX: i32,
    pub lLastY: i32,
    pub ulExtraInformation: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWKEYBOARD {
    pub MakeCode: u16,
    pub Flags: u16,
    pub Reserved: u16,
    pub VKey: u16,
    pub Message: u32,
    pub ExtraInformation: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union RAWINPUTDATA {
    pub mouse: RAWMOUSE,
    pub keyboard: RAWKEYBOARD,
    pub hid: [u8; 1],
}

#[repr(C)]
pub struct RAWINPUT {
    pub header: RAWINPUTHEADER,
    pub data: RAWINPUTDATA,
}

#[repr(C)]
pub struct RID_DEVICE_INFO {
    pub cbSize: DWORD,
    pub dwType: DWORD,
}

// --------------------------------------------------------------- hooks
pub const WH_KEYBOARD_LL: i32 = 13;
pub const WH_MOUSE_LL: i32 = 14;

pub const LLMHF_INJECTED: u8 = 0x1;
pub const LLMHF_LOWER_IL_INJECTED: u8 = 0x2;

#[repr(C)]
pub struct KBDLLHOOKSTRUCT {
    pub vkCode: DWORD,
    pub scanCode: DWORD,
    pub flags: DWORD,
    pub time: DWORD,
    pub dwExtraInfo: usize,
}

#[repr(C)]
pub struct MSLLHOOKSTRUCT {
    pub pt_x: i32,
    pub pt_y: i32,
    pub mouseData: DWORD,
    pub flags: DWORD,
    pub time: DWORD,
    pub dwExtraInfo: usize,
}

pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_KEYUP: u32 = 0x0101;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_SYSKEYUP: u32 = 0x0105;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONDOWN: u32 = 0x0204;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MBUTTONDOWN: u32 = 0x0207;
pub const WM_MBUTTONUP: u32 = 0x0208;
pub const WM_XBUTTONDOWN: u32 = 0x020B;
pub const WM_XBUTTONUP: u32 = 0x020C;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_MOUSEHWHEEL: u32 = 0x020E;

pub const XBUTTON1: u16 = 1;
pub const XBUTTON2: u16 = 2;

// ----------------------------------------------------------- SendInput
pub const INPUT_MOUSE: DWORD = 0;
pub const INPUT_KEYBOARD: DWORD = 1;

pub const KEYEVENTF_KEYUP: DWORD = 0x0002;
pub const KEYEVENTF_UNICODE: DWORD = 0x0004;
pub const KEYEVENTF_SCANCODE: DWORD = 0x0008;

pub const MOUSEEVENTF_MOVE: DWORD = 0x0001;
pub const MOUSEEVENTF_LEFTDOWN: DWORD = 0x0002;
pub const MOUSEEVENTF_LEFTUP: DWORD = 0x0004;
pub const MOUSEEVENTF_RIGHTDOWN: DWORD = 0x0008;
pub const MOUSEEVENTF_RIGHTUP: DWORD = 0x0010;
pub const MOUSEEVENTF_MIDDLEDOWN: DWORD = 0x0020;
pub const MOUSEEVENTF_MIDDLEUP: DWORD = 0x0040;
pub const MOUSEEVENTF_WHEEL: DWORD = 0x0800;
pub const MOUSEEVENTF_HWHEEL: DWORD = 0x1000;
pub const MOUSEEVENTF_XDOWN: DWORD = 0x0080;
pub const MOUSEEVENTF_XUP: DWORD = 0x0100;

pub const WHEEL_DELTA: DWORD = 120;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KEYBDINPUT {
    pub wVk: u16,
    pub wScan: u16,
    pub dwFlags: DWORD,
    pub time: DWORD,
    pub dwExtraInfo: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MOUSEINPUT {
    pub dx: i32,
    pub dy: i32,
    pub mouseData: DWORD,
    pub dwFlags: DWORD,
    pub time: DWORD,
    pub dwExtraInfo: usize,
}

#[repr(C)]
pub struct INPUT {
    pub r#type: DWORD,
    pub union: INPUTUNION,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union INPUTUNION {
    pub mi: MOUSEINPUT,
    pub ki: KEYBDINPUT,
    pub padding: [u8; 40],
}

// ----------------------------------------------------------- tray icon
pub const NIM_ADD: DWORD = 0;
pub const NIM_MODIFY: DWORD = 1;
pub const NIM_DELETE: DWORD = 2;
pub const NIM_SETVERSION: DWORD = 4;

pub const NIF_MESSAGE: DWORD = 0x01;
pub const NIF_ICON: DWORD = 0x02;
pub const NIF_TIP: DWORD = 0x04;
pub const NIF_INFO: DWORD = 0x10;

pub const NIIF_NONE: DWORD = 0;
pub const NIIF_NOSOUND: DWORD = 0x10;
pub const NIIF_RESPECT_QUIET_TIME: DWORD = 0x80;

pub const NIN_BALLOONSHOW: UINT = WM_USER + 2;
pub const NIN_BALLOONHIDE: UINT = WM_USER + 3;
pub const NIN_BALLOONTIMEOUT: UINT = WM_USER + 4;
pub const NIN_BALLOONUSERCLICK: UINT = WM_USER + 5;
pub const NIN_SELECT: UINT = WM_USER + 0;
pub const NIN_POPUPOPEN: UINT = WM_USER + 6;
pub const NIN_POPUPCLOSE: UINT = WM_USER + 7;
pub const WM_CONTEXTMENU: UINT = 0x007B;

pub const NOTIFYICON_VERSION_4: DWORD = 4;

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: DWORD,
    pub hWnd: HWND,
    pub uID: UINT,
    pub uFlags: UINT,
    pub uCallbackMessage: UINT,
    pub hIcon: HICON,
    pub szTip: [WCHAR; 128],
    pub dwState: DWORD,
    pub dwStateMask: DWORD,
    pub szInfo: [WCHAR; 256],
    pub uVersion: UINT,
    pub szInfoTitle: [WCHAR; 64],
    pub dwInfoFlags: DWORD,
    pub guidItem: [u8; 16],
    pub hBalloonIcon: HICON,
}

// ------------------------------------------------------------- menus
pub const MF_STRING: DWORD = 0x0000;
pub const MF_SEPARATOR: DWORD = 0x0800;
pub const MF_POPUP: DWORD = 0x0010;
pub const MF_CHECKED: DWORD = 0x0008;
pub const MF_GRAYED: DWORD = 0x0001;
pub const MF_DISABLED: DWORD = 0x0002;
pub const TPM_RIGHTBUTTON: DWORD = 0x0002;
pub const TPM_RETURNCMD: DWORD = 0x0100;
pub const TPM_NONOTIFY: DWORD = 0x0080;

pub const MFT_STRING: DWORD = 0;
pub const MFT_SEPARATOR: DWORD = 1;
pub const MIIM_STATE: DWORD = 0x0001;
pub const MIIM_ID: DWORD = 0x0002;
pub const MIIM_SUBMENU: DWORD = 0x0004;
pub const MIIM_STRING: DWORD = 0x0040;
pub const MIIM_FTYPE: DWORD = 0x0100;
pub const MFS_CHECKED: DWORD = 0x0008;
pub const MFS_ENABLED: DWORD = 0;
pub const MFS_GRAYED: DWORD = 0x0003;

#[repr(C)]
pub struct MENUITEMINFOW {
    pub cbSize: UINT,
    pub fMask: UINT,
    pub fType: UINT,
    pub fState: UINT,
    pub wID: UINT,
    pub hSubMenu: HMENU,
    pub hbmpChecked: HBRUSH,
    pub hbmpUnchecked: HBRUSH,
    pub dwItemData: usize,
    pub dwTypeData: *mut WCHAR,
    pub cch: UINT,
    pub hbmpItem: HBRUSH,
}

// -------------------------------------------------------- foreground app
pub const PROCESS_QUERY_LIMITED_INFORMATION: DWORD = 0x1000;

// ------------------------------------------------------------- registry
pub const HKEY_CURRENT_USER: HANDLE = 0x8000_0001usize as HANDLE;
pub const KEY_SET_VALUE: u32 = 0x0002;
pub const REG_SZ: u32 = 1;

// ------------------------------------------------------------- errors
pub const FORMAT_MESSAGE_FROM_SYSTEM: DWORD = 0x1000;
pub const FORMAT_MESSAGE_IGNORE_INSERTS: DWORD = 0x200;
pub const WAIT_TIMEOUT: DWORD = 102;

// ---------------------------------------------------------------- DDE
pub const SW_SHOWNORMAL: i32 = 1;
pub const SEE_MASK_DEFAULT: u32 = 0;

// ---------------------------------------------------------------- fonts
pub const DEFAULT_GUI_FONT: usize = 17;

// ----------------------------------------------------------- function ptr
pub type WNDPROC =
    Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>;
pub type HOOKPROC = Option<
    unsafe extern "system" fn(i32, WPARAM, LPARAM) -> LRESULT,
>;

#[repr(C)]
pub struct WNDCLASSW {
    pub style: UINT,
    pub lpfnWndProc: WNDPROC,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HANDLE,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const WCHAR,
    pub lpszClassName: *const WCHAR,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: UINT,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: DWORD,
    pub pt_x: i32,
    pub pt_y: i32,
}

#[repr(C)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

// =================================================================
// kernel32
// =================================================================
#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(lpModuleName: *const WCHAR) -> HINSTANCE;
    pub fn GetLastError() -> DWORD;
    pub fn FormatMessageW(
        dwFlags: DWORD,
        lpSource: *const c_void,
        dwMessageId: DWORD,
        dwLanguageId: DWORD,
        lpBuffer: *mut WCHAR,
        nSize: DWORD,
        Arguments: *const c_void,
    ) -> DWORD;
    pub fn QueryPerformanceCounter(lpPerformanceCount: *mut i64) -> BOOL;
    pub fn QueryPerformanceFrequency(lpFrequency: *mut i64) -> BOOL;
    pub fn CreateFileW(
        lpFileName: *const WCHAR,
        dwDesiredAccess: DWORD,
        dwShareMode: DWORD,
        lpSecurityAttributes: *const c_void,
        dwCreationDisposition: DWORD,
        dwFlagsAndAttributes: DWORD,
        hTemplateFile: HANDLE,
    ) -> HANDLE;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
    pub fn OpenProcess(
        dwDesiredAccess: DWORD,
        bInheritHandle: BOOL,
        dwProcessId: DWORD,
    ) -> HANDLE;
    pub fn QueryFullProcessImageNameW(
        hProcess: HANDLE,
        dwFlags: DWORD,
        lpExeName: *mut WCHAR,
        lpdwSize: *mut DWORD,
    ) -> BOOL;
    pub fn GetExitCodeProcess(hProcess: HANDLE, lpExitCode: *mut DWORD) -> BOOL;
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD;
    pub fn CreateProcessW(
        lpApplicationName: *const WCHAR,
        lpCommandLine: *mut WCHAR,
        lpProcessAttributes: *const c_void,
        lpThreadAttributes: *const c_void,
        bInheritHandles: BOOL,
        dwCreationFlags: DWORD,
        lpEnvironment: *const c_void,
        lpCurrentDirectory: *const WCHAR,
        lpStartupInfo: *mut STARTUPINFOW,
        lpProcessInformation: *mut PROCESS_INFORMATION,
    ) -> BOOL;
    pub fn GetCurrentProcessId() -> DWORD;
    pub fn lstrlenW(lpString: *const WCHAR) -> i32;
    pub fn WideCharToMultiByte(
        CodePage: DWORD,
        dwFlags: DWORD,
        lpWideCharStr: *const WCHAR,
        cchWideChar: i32,
        lpMultiByteStr: *mut u8,
        cbMultiByte: i32,
        lpDefaultChar: *const u8,
        lpUsedDefaultChar: *mut BOOL,
    ) -> i32;
    pub fn MultiByteToWideChar(
        CodePage: DWORD,
        dwFlags: DWORD,
        lpMultiByteStr: *const u8,
        cbMultiByte: i32,
        lpWideCharStr: *mut WCHAR,
        cchWideChar: i32,
    ) -> i32;
    pub fn GetPrivateProfileStringW(
        lpAppName: *const WCHAR,
        lpKeyName: *const WCHAR,
        lpDefault: *const WCHAR,
        lpReturnedString: *mut WCHAR,
        nSize: DWORD,
        lpFileName: *const WCHAR,
    ) -> DWORD;
    pub fn WritePrivateProfileStringW(
        lpAppName: *const WCHAR,
        lpKeyName: *const WCHAR,
        lpString: *const WCHAR,
        lpFileName: *const WCHAR,
    ) -> BOOL;
}

#[repr(C)]
pub struct STARTUPINFOW {
    pub cb: DWORD,
    pub lpReserved: *mut WCHAR,
    pub lpDesktop: *mut WCHAR,
    pub lpTitle: *mut WCHAR,
    pub dwX: DWORD,
    pub dwY: DWORD,
    pub dwXSize: DWORD,
    pub dwYSize: DWORD,
    pub dwXCountChars: DWORD,
    pub dwYCountChars: DWORD,
    pub dwFillAttribute: DWORD,
    pub dwFlags: DWORD,
    pub wShowWindow: u16,
    pub cbReserved2: u16,
    pub lpReserved2: *mut u8,
    pub hStdInput: HANDLE,
    pub hStdOutput: HANDLE,
    pub hStdError: HANDLE,
}

#[repr(C)]
pub struct PROCESS_INFORMATION {
    pub hProcess: HANDLE,
    pub hThread: HANDLE,
    pub dwProcessId: DWORD,
    pub dwThreadId: DWORD,
}

// =================================================================
// user32
// =================================================================
#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(lpWndClass: *const WNDCLASSW) -> ATOM;
    pub fn CreateWindowExW(
        dwExStyle: DWORD,
        lpClassName: *const WCHAR,
        lpWindowName: *const WCHAR,
        dwStyle: DWORD,
        x: i32,
        y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: HWND,
        hMenu: HMENU,
        hInstance: HINSTANCE,
        lpParam: *const c_void,
    ) -> HWND;
    pub fn DestroyWindow(hWnd: HWND) -> BOOL;
    pub fn ShowWindow(hWnd: HWND, nCmdShow: i32) -> BOOL;
    pub fn UpdateWindow(hWnd: HWND) -> BOOL;
    pub fn DefWindowProcW(
        hWnd: HWND,
        Msg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
    ) -> LRESULT;
    pub fn GetMessageW(
        lpMsg: *mut MSG,
        hWnd: HWND,
        wMsgFilterMin: UINT,
        wMsgFilterMax: UINT,
    ) -> i32;
    pub fn PeekMessageW(
        lpMsg: *mut MSG,
        hWnd: HWND,
        wMsgFilterMin: UINT,
        wMsgFilterMax: UINT,
        wRemoveMsg: UINT,
    ) -> BOOL;
    pub fn TranslateMessage(lpMsg: *const MSG) -> BOOL;
    pub fn DispatchMessageW(lpMsg: *const MSG) -> LRESULT;
    pub fn PostQuitMessage(nExitCode: i32);
    pub fn PostMessageW(
        hWnd: HWND,
        Msg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
    ) -> BOOL;
    pub fn SendMessageW(
        hWnd: HWND,
        Msg: UINT,
        wParam: WPARAM,
        lParam: LPARAM,
    ) -> LRESULT;
    pub fn SetTimer(hWnd: HWND, nIDEvent: usize, uElapse: UINT, lpTimerFunc: *const c_void) -> usize;
    pub fn KillTimer(hWnd: HWND, nIDEvent: usize) -> BOOL;
    pub fn GetRawInputDeviceList(
        pRawInputDeviceList: *mut RAWINPUTDEVICELIST,
        puiNumDevices: *mut UINT,
        cbSize: UINT,
    ) -> UINT;
    pub fn GetRawInputDeviceInfoW(
        hDevice: HANDLE,
        uiCommand: DWORD,
        pData: *mut c_void,
        pcbSize: *mut UINT,
    ) -> UINT;
    pub fn RegisterRawInputDevices(
        pRawInputDevices: *const RAWINPUTDEVICE,
        uiNumDevices: UINT,
        cbSize: UINT,
    ) -> BOOL;
    pub fn GetRawInputData(
        hRawInput: HRAWINPUT,
        uiCommand: UINT,
        pData: *mut c_void,
        pcbSize: *mut UINT,
        cbSizeHeader: UINT,
    ) -> UINT;
    pub fn SetWindowsHookExW(
        idHook: i32,
        lpfn: HOOKPROC,
        hmod: HINSTANCE,
        dwThreadId: DWORD,
    ) -> HHOOK;
    pub fn UnhookWindowsHookEx(hhk: HHOOK) -> BOOL;
    pub fn CallNextHookEx(
        hhk: HHOOK,
        nCode: i32,
        wParam: WPARAM,
        lParam: LPARAM,
    ) -> LRESULT;
    pub fn SendInput(cInputs: UINT, pInputs: *const INPUT, cbSize: i32) -> UINT;
    pub fn GetForegroundWindow() -> HWND;
    pub fn GetWindowThreadProcessId(
        hWnd: HWND,
        lpdwProcessId: *mut DWORD,
    ) -> DWORD;
    pub fn Shell_NotifyIconW(
        dwMessage: DWORD,
        lpData: *mut NOTIFYICONDATAW,
    ) -> BOOL;
    pub fn LoadIconW(hInstance: HINSTANCE, lpIconName: *const WCHAR) -> HICON;
    pub fn LoadCursorW(hInstance: HINSTANCE, lpCursorName: *const WCHAR) -> HANDLE;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn DestroyMenu(hMenu: HMENU) -> BOOL;
    pub fn AppendMenuW(
        hMenu: HMENU,
        uFlags: DWORD,
        uIDNewItem: usize,
        lpNewItem: *const WCHAR,
    ) -> BOOL;
    pub fn TrackPopupMenuEx(
        hMenu: HMENU,
        uFlags: DWORD,
        x: i32,
        y: i32,
        hWnd: HWND,
        lpExcludeRect: *const c_void,
    ) -> BOOL;
    pub fn GetCursorPos(lpPoint: *mut POINT) -> BOOL;
    pub fn GetSystemMetrics(nIndex: i32) -> i32;
    pub fn SetForegroundWindow(hWnd: HWND) -> BOOL;
    pub fn MessageBoxW(
        hWnd: HWND,
        lpText: *const WCHAR,
        lpCaption: *const WCHAR,
        uType: UINT,
    ) -> i32;
    pub fn GetDlgItem(hDlg: HWND, nIDDlgItem: i32) -> HWND;
    pub fn SetWindowPos(
        hWnd: HWND,
        hWndInsertAfter: HWND,
        X: i32,
        Y: i32,
        cx: i32,
        cy: i32,
        uFlags: UINT,
    ) -> BOOL;
    pub fn SetWindowTextW(hWnd: HWND, lpString: *const WCHAR) -> BOOL;
    pub fn GetWindowTextW(
        hWnd: HWND,
        lpString: *mut WCHAR,
        nMaxCount: i32,
    ) -> i32;
    pub fn GetWindowTextLengthW(hWnd: HWND) -> i32;
    pub fn EnableWindow(hWnd: HWND, bEnable: BOOL) -> BOOL;
    pub fn IsWindowVisible(hWnd: HWND) -> BOOL;
    pub fn InvalidateRect(
        hWnd: HWND,
        lpRect: *const c_void,
        bErase: BOOL,
    ) -> BOOL;
    pub fn BeginPaint(hWnd: HWND, lpPaint: *mut c_void) -> HDC;
    pub fn EndPaint(hWnd: HWND, lpPaint: *mut c_void) -> BOOL;
    pub fn FillRect(hdc: HDC, lprc: *const c_void, hbr: HBRUSH) -> i32;
    pub fn SetRect(lprc: *mut c_void, x1: i32, y1: i32, x2: i32, y2: i32) -> BOOL;
    pub fn DrawTextW(
        hdc: HDC,
        lpchText: *mut WCHAR,
        cchText: i32,
        lprc: *mut c_void,
        format: UINT,
    ) -> i32;
    pub fn MessageBoxTimeoutW(
        hWnd: HWND,
        lpText: *const WCHAR,
        lpCaption: *const WCHAR,
        uType: UINT,
        wLanguageId: WORD,
        dwMilliseconds: DWORD,
    ) -> i32;
    pub fn SetWindowLongPtrW(hWnd: HWND, nIndex: i32, dwNewLong: isize) -> isize;
    pub fn GetWindowLongPtrW(hWnd: HWND, nIndex: i32) -> isize;
    pub fn GetClientRect(hWnd: HWND, lpRect: *mut c_void) -> BOOL;
    pub fn ScreenToClient(hWnd: HWND, lpPoint: *mut POINT) -> BOOL;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RAWINPUTDEVICELIST {
    pub hDevice: HANDLE,
    pub dwType: DWORD,
}

// =================================================================
// shell32 / hid / gdi32
// =================================================================
#[link(name = "shell32")]
extern "system" {
    pub fn ShellExecuteW(
        hwnd: HWND,
        lpOperation: *const WCHAR,
        lpFile: *const WCHAR,
        lpParameters: *const WCHAR,
        lpDirectory: *const WCHAR,
        nShowCmd: i32,
    ) -> HINSTANCE;
    pub fn ExtractIconExW(
        lpszFile: *const WCHAR,
        nIconIndex: i32,
        phiconLarge: *mut HICON,
        phiconSmall: *mut HICON,
        nIcons: UINT,
    ) -> UINT;
}

#[link(name = "hid")]
extern "system" {
    pub fn HidD_GetProductString(
        hidDeviceObject: HANDLE,
        buffer: *mut c_void,
        bufferLength: DWORD,
    ) -> BOOL;
    pub fn HidD_GetPreparsedData(
        hidDeviceObject: HANDLE,
        preparsedData: *mut HANDLE,
    ) -> BOOL;
    pub fn HidD_FreePreparsedData(preparsedData: HANDLE) -> BOOL;
    pub fn HidP_GetCaps(
        preparsedData: HANDLE,
        capabilities: *mut HIDP_CAPS,
    ) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn GetStockObject(i: i32) -> HANDLE;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegOpenKeyExW(
        hKey: HANDLE,
        lpSubKey: *const WCHAR,
        ulOptions: DWORD,
        samDesired: u32,
        phkResult: *mut HANDLE,
    ) -> i32;
    pub fn RegSetValueExW(
        hKey: HANDLE,
        lpValueName: *const WCHAR,
        lpReserved: DWORD,
        dwType: DWORD,
        lpData: *const u8,
        cbData: DWORD,
    ) -> i32;
    pub fn RegDeleteValueW(hKey: HANDLE, lpValueName: *const WCHAR) -> i32;
    pub fn RegQueryValueExW(
        hKey: HANDLE,
        lpValueName: *const WCHAR,
        lpReserved: *const DWORD,
        lpType: *mut DWORD,
        lpData: *mut u8,
        lpcbData: *mut DWORD,
    ) -> i32;
    pub fn RegCloseKey(hKey: HANDLE) -> i32;
}

#[repr(C)]
pub struct HIDP_CAPS {
    pub usage: u16,
    pub usage_page: u16,
    pub input_report_byte_length: u16,
    pub output_report_byte_length: u16,
    pub feature_report_byte_length: u16,
    pub reserved: [u16; 17],
    pub number_link_collection_nodes: u16,
    pub number_input_button_caps: u16,
    pub number_input_value_caps: u16,
    pub number_input_data_indices: u16,
    pub number_output_button_caps: u16,
    pub number_output_value_caps: u16,
    pub number_output_data_indices: u16,
    pub number_feature_button_caps: u16,
    pub number_feature_value_caps: u16,
    pub number_feature_data_indices: u16,
}
