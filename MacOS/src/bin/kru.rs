// Made with Open Code (AI) for the world
//! Key Remapper Ultra for macOS - program entry. The program is ONE
//! faceless process: the menu bar tray is the control centre (the
//! project rule of every port), the run loop drives everything.

fn main() {
    unsafe {
        let code = kru_macos::app::run();
        std::process::exit(code);
    }
}
