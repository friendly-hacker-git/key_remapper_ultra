// Made with Open Code (AI) for the world
//! Root crate of the Key Remapper Ultra daemon and CLI: the Linux
//! input backends, the profile store and the daemon itself. The
//! platform independent logic (profiles, rules, the remapping engine)
//! lives in the `kru_core` crate.

pub mod cli;
pub mod daemon;
pub mod linux;
pub mod store;
