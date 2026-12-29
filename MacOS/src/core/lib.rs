// Made with Open Code (AI) for the world
//! Key Remapper Ultra - core library.
//!
//! Everything here is plain Rust standard library only, so the daemon
//! stays small, fast and dependency free. The modules:
//!
//! * [`keys`] - key codes and their names (the vocabulary of profiles)
//! * [`action`] - what a mapped key DOES (emit a key, type text, switch
//!   the profile, cycle the pointer speed, run a program, ...)
//! * [`profile`] - the .txt profile format: parse, validate, write
//! * [`engine`] - the remapping state machine (press / hold / combos /
//!   anti-lock / pointer speed / profile switching)
//! * [`settings`] - global settings (behaviour on exit, app rules)

pub mod action;
pub mod apprules;
pub mod engine;
pub mod keys;
pub mod profile;
pub mod settings;

pub const APP_NAME: &str = "Key Remapper Ultra";
pub const APP_VERSION: &str = "0.1.0";
pub const BRANDING: &str = "Made with Open Code (AI) for the world";
pub const AUTHOR: &str = "Open Code (AI) with @FriendlyHacker";
pub const LICENSE_NAME: &str = "CC0 1.0 Universal";
