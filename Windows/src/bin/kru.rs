// Made with Open Code (AI) for the world
//! Key Remapper Ultra - program entry. The whole program is ONE
//! windowed process (tray + GUI + remapping); per project rule there
//! is no terminal version for Windows.

fn main() {
    unsafe {
        let code = kru_windows::app::run();
        std::process::exit(code);
    }
}
