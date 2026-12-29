// Made with Open Code (AI) for the world
//! Linux input backends, written directly against the kernel ABI
//! (evdev + uinput). No external crates, no root at run time.
//!
//! * [`list_devices`] - reads name, ids and key capabilities of every
//!   `/dev/input/event*` device (for the device list, the profile
//!   template generator and the GUI),
//! * [`EvdevDevice`] - opens a device, grabs it exclusively so the
//!   system only sees our remapped events, reads events,
//! * [`UinputDevice`] - the virtual device that everything is written
//!   to (keys, wheel, two stick axes, relative mouse movement).
//!
//! Access without root needs the `input` permission: the packages
//! install a udev rule for that (see `install.sh`); the daemon says so
//! clearly when access is missing instead of failing silently.

use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::io::AsRawFd;

extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
}

// ------------------------------------------------------------- ioctl codes
// Linux ioctl request encoding: _IOC(dir << 30 | size << 16 | type << 8 | nr)
const fn ioc(dir: u32, typ: u32, nr: u32, size: u32) -> u64 {
    ((dir << 30) | (size << 16) | (typ << 8) | nr) as u64
}
const IOC_READ: u32 = 2;
const IOC_WRITE: u32 = 1;
const IOC_NONE: u32 = 0;

const EV_SYN: u16 = 0x00;
const EV_KEY: u16 = 0x01;
const EV_REL: u16 = 0x02;
const EV_ABS: u16 = 0x03;

const EVIOCGID: u64 = ioc(IOC_READ, b'E' as u32, 0x02, 8);
const EVIOCGBIT_EV: u64 = ioc(IOC_READ, b'E' as u32, 0x20, 4);
const EVIOCGBIT_KEY: u64 = ioc(IOC_READ, b'E' as u32, 0x20 + 1, 96);
const EVIOCGRAB: u64 = ioc(IOC_WRITE, b'E' as u32, 0x90, 4);
const EVIOCGNAME: u64 = ioc(IOC_READ, b'E' as u32, 0x06, 256);

const UI_SET_EVBIT: u64 = ioc(IOC_WRITE, b'U' as u32, 100, 4);
const UI_SET_KEYBIT: u64 = ioc(IOC_WRITE, b'U' as u32, 101, 4);
const UI_SET_RELBIT: u64 = ioc(IOC_WRITE, b'U' as u32, 102, 4);
const UI_SET_ABSBIT: u64 = ioc(IOC_WRITE, b'U' as u32, 103, 4);
const UI_DEV_CREATE: u64 = ioc(IOC_NONE, b'U' as u32, 1, 0);
const UI_DEV_DESTROY: u64 = ioc(IOC_NONE, b'U' as u32, 2, 0);

/// Highest valid key code (KEY_MAX).
pub const KEY_MAX: usize = 0x2ff;
/// Number of ABS axes (ABS_CNT).
pub const ABS_CNT: usize = 64;

const REL_X: u16 = 0;
const REL_Y: u16 = 1;
const REL_WHEEL: u16 = 8;
const REL_HWHEEL: u16 = 6;

/// The kernel `struct input_id` (bustype, vendor, product, version).
#[derive(Debug, Clone, Copy, Default)]
pub struct InputId {
    pub bustype: u16,
    pub vendor: u16,
    pub product: u16,
    pub version: u16,
}

/// A physical input device as seen in /dev/input.
#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub path: String,
    pub name: String,
    pub id: InputId,
    /// All keys/buttons the device reports (for the template).
    pub keys: Vec<u16>,
    /// True when the device also reports relative axes (a mouse).
    pub is_pointer: bool,
    /// True when the device reports absolute axes (joystick/pad).
    pub is_joystick: bool,
}

impl DeviceInfo {
    /// The device identity profiles match on (vendor:product, hex).
    pub fn identity(&self) -> String {
        format!("{:04x}:{:04x}", self.id.vendor, self.id.product)
    }
}

fn ioctl_read(fd: i32, request: u64, buffer: &mut [u8]) -> std::io::Result<i32> {
    let rc = unsafe {
        ioctl(fd, request as u64, buffer.as_mut_ptr() as *const std::ffi::c_void)
    };
    if rc < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(rc)
}

fn ioctl_int(fd: i32, request: u64, value: i32) -> std::io::Result<()> {
    let rc = unsafe { ioctl(fd, request as u64, value) };
    if rc < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

/// Reads one device; returns None when the file cannot be opened or is
/// not an input device. `key_details` also reads the key map (the
/// template generator needs it, the plain list does not).
pub fn read_device(path: &str, key_details: bool) -> Option<DeviceInfo> {
    let file = File::open(path).ok()?;
    let fd = file.as_raw_fd();

    // Identity first: not every /dev/input file is a usable device.
    let mut raw_id = [0u8; 8];
    ioctl_read(fd, EVIOCGID, &mut raw_id).ok()?;
    let id = InputId {
        bustype: u16::from_ne_bytes([raw_id[0], raw_id[1]]),
        vendor: u16::from_ne_bytes([raw_id[2], raw_id[3]]),
        product: u16::from_ne_bytes([raw_id[4], raw_id[5]]),
        version: u16::from_ne_bytes([raw_id[6], raw_id[7]]),
    };

    let mut name_buf = [0u8; 256];
    let name_len = ioctl_read(fd, EVIOCGNAME, &mut name_buf).unwrap_or(0).max(0) as usize;
    let name = String::from_utf8_lossy(&name_buf[..name_len.min(255)])
        .trim_end_matches('\0')
        .trim()
        .to_string();

    // Which event types does the device support?
    let mut ev_bits = [0u8; 4];
    let mut is_pointer = false;
    let mut is_joystick = false;
    if ioctl_read(fd, EVIOCGBIT_EV, &mut ev_bits).is_ok() {
        let types = u32::from_ne_bytes(ev_bits);
        is_pointer = types & (1 << EV_REL) != 0;
        is_joystick = types & (1 << EV_ABS) != 0;
        if types & (1 << EV_KEY) == 0 && !is_pointer && !is_joystick {
            return None; // nothing we could remap or pass through
        }
    }

    let mut keys = Vec::new();
    if key_details {
        let mut key_bits = [0u8; 96];
        if ioctl_read(fd, EVIOCGBIT_KEY, &mut key_bits).is_ok() {
            for byte_index in 0..96 {
                for bit in 0..8 {
                    if key_bits[byte_index] & (1 << bit) != 0 {
                        let code = byte_index * 8 + bit;
                        if code > 0 && code <= KEY_MAX {
                            // Skip the pure LED-ish codes and tester keys.
                            if code != 248 && code != 249 {
                                keys.push(code as u16);
                            }
                        }
                    }
                }
            }
        }
    }
    Some(DeviceInfo { path: path.to_string(), name, id, keys, is_pointer, is_joystick })
}

/// Lists all usable input devices, sorted by name.
pub fn list_devices(key_details: bool) -> Vec<DeviceInfo> {
    let mut devices = Vec::new();
    let mut entries: Vec<String> = Vec::new();
    if let Ok(list) = std::fs::read_dir("/dev/input") {
        for entry in list.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("event") {
                entries.push(name);
            }
        }
    }
    entries.sort_natural();
    for entry in entries {
        let path = format!("/dev/input/{}", entry);
        if let Some(device) = read_device(&path, key_details) {
            devices.push(device);
        }
    }
    devices
}

/// Natural sort for event0..event63 (event2 before event10).
trait SortNatural {
    fn sort_natural(&mut self);
}
impl SortNatural for Vec<String> {
    fn sort_natural(&mut self) {
        self.sort_by_key(|item| {
            let digits: String = item.chars().skip(5).take_while(|c| c.is_ascii_digit()).collect();
            let number: u64 = digits.parse().unwrap_or(999);
            (number, item.clone())
        });
    }
}

/// One open, exclusively grabbed physical device.
pub struct EvdevDevice {
    pub info: DeviceInfo,
    file: File,
    grabbed: bool,
}

/// A raw event read from a device.
#[derive(Debug, Clone, Copy)]
pub struct RawEvent {
    pub kind: u16,
    pub code: u16,
    pub value: i32,
}

impl EvdevDevice {
    /// Opens the device WITHOUT grabbing it (reading the state).
    pub fn open(path: &str) -> std::io::Result<EvdevDevice> {
        let info = read_device(path, true)
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "not an input device"))?;
        let file = File::open(path)?;
        Ok(EvdevDevice { info, file, grabbed: false })
    }

    /// Takes the device exclusively: from now on the system only sees
    /// what we write into our virtual device. Reversible.
    pub fn grab(&mut self) -> std::io::Result<()> {
        if self.grabbed {
            return Ok(());
        }
        ioctl_int(self.file.as_raw_fd(), EVIOCGRAB, 1)?;
        self.grabbed = true;
        Ok(())
    }

    /// Gives the device back (used on exit with "restore defaults").
    pub fn ungrab(&mut self) {
        if self.grabbed {
            let _ = ioctl_int(self.file.as_raw_fd(), EVIOCGRAB, 0);
            self.grabbed = false;
        }
    }

    /// Waits up to `timeout_ms` for events; returns what arrived.
    /// A timeout returns an empty vector (the daemon ticks its engine
    /// timers with the same rhythm).
    pub fn read_events(&mut self, timeout_ms: i32) -> std::io::Result<Vec<RawEvent>> {
        // poll(2) on the raw fd: (fds, nfds, timeout)
        #[repr(C)]
        struct PollFd {
            fd: i32,
            events: i16,
            revents: i16,
        }
        extern "C" {
            fn poll(fds: *mut PollFd, nfds: u64, timeout: i32) -> i32;
        }
        let mut fds = PollFd { fd: self.file.as_raw_fd(), events: 0x0001 /*POLLIN*/, revents: 0 };
        let rc = unsafe { poll(&mut fds as *mut PollFd, 1, timeout_ms) };
        if rc < 0 {
            return Err(std::io::Error::last_os_error());
        }
        if rc == 0 {
            return Ok(Vec::new()); // timeout: just a timer tick
        }
        // input_event (64 bit): time(16) type(2) code(2) value(4)
        let mut events = Vec::new();
        let mut buffer = [0u8; 24 * 64];
        let read = self.file.read(&mut buffer)?;
        let mut offset = 0;
        while offset + 24 <= read {
            let kind = u16::from_ne_bytes([buffer[offset + 16], buffer[offset + 17]]);
            let code = u16::from_ne_bytes([buffer[offset + 18], buffer[offset + 19]]);
            let value =
                i32::from_ne_bytes([buffer[offset + 20], buffer[offset + 21], buffer[offset + 22], buffer[offset + 23]]);
            if kind != EV_SYN {
                events.push(RawEvent { kind, code, value });
            }
            offset += 24;
        }
        Ok(events)
    }
}

impl Drop for EvdevDevice {
    fn drop(&mut self) {
        self.ungrab();
    }
}

/// The virtual device all remapped output is written to.
pub struct UinputDevice {
    file: File,
}

impl UinputDevice {
    /// Creates `/dev/uinput` with a keyboard/mouse/joystick combo:
    /// every standard key, the mouse axes, the wheel and two stick
    /// axes (unit values -1..1 scaled to 32767 like a real stick).
    pub fn create(name: &str, id: InputId) -> std::io::Result<UinputDevice> {
        let file = OpenOptions::new().write(true).read(true).open("/dev/uinput")?;
        let fd = file.as_raw_fd();
        ioctl_int(fd, UI_SET_EVBIT, EV_KEY as i32)?;
        ioctl_int(fd, UI_SET_EVBIT, EV_REL as i32)?;
        ioctl_int(fd, UI_SET_EVBIT, EV_ABS as i32)?;
        ioctl_int(fd, UI_SET_EVBIT, EV_SYN as i32)?;
        // The full key range: any mapped key can be emitted.
        for code in 1..=KEY_MAX {
            ioctl_int(fd, UI_SET_KEYBIT, code as i32)?;
        }
        for rel in [REL_X, REL_Y, REL_WHEEL, REL_HWHEEL] {
            ioctl_int(fd, UI_SET_RELBIT, rel as i32)?;
        }
        const STICK_AXES: [u16; 2] = [0, 1]; // ABS_X, ABS_Y
        for axis in STICK_AXES {
            ioctl_int(fd, UI_SET_ABSBIT, axis as i32)?;
        }
        // uinput_user_dev (the classic, still supported layout).
        #[repr(C)]
        struct UinputUserDev {
            name: [u8; 80],
            id: [u8; 8],
            ff_effects_max: i32,
            absmax: [i64; ABS_CNT],
            absmin: [i64; ABS_CNT],
            absfuzz: [i64; ABS_CNT],
            absflat: [i64; ABS_CNT],
        }
        let mut dev = UinputUserDev {
            name: [0; 80],
            id: [0; 8],
            ff_effects_max: 0,
            absmax: [0; ABS_CNT],
            absmin: [0; ABS_CNT],
            absfuzz: [0; ABS_CNT],
            absflat: [0; ABS_CNT],
        };
        let bytes = name.as_bytes();
        dev.name[..bytes.len().min(79)].copy_from_slice(&bytes[..bytes.len().min(79)]);
        dev.id[0..2].copy_from_slice(&id.bustype.to_ne_bytes());
        dev.id[2..4].copy_from_slice(&id.vendor.to_ne_bytes());
        dev.id[4..6].copy_from_slice(&id.product.to_ne_bytes());
        dev.id[6..8].copy_from_slice(&id.version.to_ne_bytes());
        dev.id[0..2].copy_from_slice(&0x0006u16.to_ne_bytes()); // bustype: virtual
        dev.absmax[0] = 32767;
        dev.absmax[1] = 32767;
        dev.absmin[0] = -32767;
        dev.absmin[1] = -32767;
        {
            let mut writer = &file;
            writer.write_all(unsafe {
                std::slice::from_raw_parts(
                    &dev as *const UinputUserDev as *const u8,
                    std::mem::size_of::<UinputUserDev>(),
                )
            })?;
        }
        ioctl_int(fd, UI_DEV_CREATE, 0)?;
        Ok(UinputDevice { file })
    }

    /// Writes one event (buffered; call [`UinputDevice::flush`]).
    fn emit(&mut self, kind: u16, code: u16, value: i32) -> std::io::Result<()> {
        // input_event with a zeroed time: the kernel stamps it itself.
        let mut buffer = [0u8; 24];
        buffer[16..18].copy_from_slice(&kind.to_ne_bytes());
        buffer[18..20].copy_from_slice(&code.to_ne_bytes());
        buffer[20..24].copy_from_slice(&value.to_ne_bytes());
        self.file.write_all(&buffer)
    }

    /// Sends the report (SYN_REPORT) so the events become visible.
    pub fn flush(&mut self) -> std::io::Result<()> {
        self.emit(EV_SYN, 0, 0)?;
        self.file.flush()
    }

    /// A key press or release.
    pub fn key(&mut self, code: u16, pressed: bool) -> std::io::Result<()> {
        self.emit(EV_KEY, code, if pressed { 1 } else { 0 })
    }

    /// A mouse movement (already scaled by the daemon).
    pub fn relative(&mut self, dx: i32, dy: i32) -> std::io::Result<()> {
        if dx != 0 {
            self.emit(EV_REL, REL_X, dx)?;
        }
        if dy != 0 {
            self.emit(EV_REL, REL_Y, dy)?;
        }
        Ok(())
    }

    /// One wheel step.
    pub fn wheel(&mut self, code: u16, steps: i32) -> std::io::Result<()> {
        self.emit(EV_REL, code, steps)
    }

    /// A stick axis value in the unit range -1..1 (scaled to 32767).
    pub fn axis(&mut self, axis: u16, unit: i32) -> std::io::Result<()> {
        let scaled = (unit as i64 * 32767).clamp(-32767, 32767) as i32;
        self.emit(EV_ABS, axis, scaled)
    }

    /// Releases every synthesized key of a whole combination.
    pub fn release_combo(&mut self, keys: &[u16]) -> std::io::Result<()> {
        for code in keys.iter().rev() {
            self.key(*code, false)?;
        }
        Ok(())
    }
}

impl Drop for UinputDevice {
    fn drop(&mut self) {
        let _ = ioctl_int(self.file.as_raw_fd(), UI_DEV_DESTROY, 0);
    }
}

/// True when the user may use the input system (checked at start).
pub fn input_access_ok() -> bool {
    // Reading device names works for everyone; uinput needs the rule.
    File::open("/dev/uinput").is_ok()
}

/// A short multi line explanation shown when access is missing.
pub fn access_hint() -> String {
    "The input system is not accessible for this user.\n\
     The packages install a udev rule that grants it - reinstall the\n\
     package or run the one time setup from the README:\n\
       sudo cp /usr/share/key-remapper-ultra/70-key-remapper-ultra.rules /etc/udev/rules.d/ && sudo udevadm control --reload && sudo udevadm trigger"
        .to_string()
}
