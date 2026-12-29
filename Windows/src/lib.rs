// Made with Open Code (AI) for the world
//! Key Remapper Ultra for Windows - library root.
//!
//! Platform layer modules (everything above the shared `kru-core`):
//! * [`ffi`] - the Win32 declarations (plain C ABI, no crates)
//! * [`devices`] - keyboard/mouse discovery via raw input
//! * [`input`] - device attribution (raw input) + low level hooks
//! * [`output`] - SendInput (scan codes, unicode text, wheel, moves)
//! * [`tray`] - system tray, menu per device, silent balloons
//! * [`gui`] - the main window (rows per device)
//! * [`editor`] - the visual profile editor
//! * [`app`] - state, message loop, engine output execution
//! * [`store`] - profiles + settings in %APPDATA%

pub mod app;
pub mod devices;
pub mod editor;
pub mod ffi;
pub mod gui;
pub mod input;
pub mod output;
pub mod store;
pub mod tray;
