// Made with Open Code (AI) for the world
//! Key Remapper Ultra for macOS - library root.
//!
//! Platform layer modules (everything above the shared `kru-core`):
//! * [`ffi`] - macOS C declarations (CoreGraphics, IOKit, CoreFoundation,
//!   the Objective-C runtime) - no external crates
//! * [`keys_mac`] - profile key names <-> macOS virtual key codes
//! * [`devices`] - keyboard/mouse discovery via IOHIDManager
//! * [`events`] - the CGEventTap (read + swallow) + attribution model
//! * [`output`] - CGEventPost (keys, unicode text, wheel, moves)
//! * [`tray`] - the menu bar tray (NSStatusItem + NSMenu via objc)
//! * [`notify`] - silent notifications
//! * [`app`] - state, run loop, engine output execution
//! * [`store`] - profiles + settings in ~/Library/Application Support

pub mod app;
pub mod devices;
pub mod events;
pub mod ffi;
pub mod keys_mac;
pub mod notify;
pub mod output;
pub mod store;
pub mod tray;
