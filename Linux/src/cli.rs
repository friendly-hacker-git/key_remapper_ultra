// Made with Open Code (AI) for the world
//! The command line interface. Commands that need the running daemon
//! go through its socket (status, devices, switch, template while a
//! device is hot); everything else (profiles, export, import) works
//! directly on the store.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

use crate::store::Store;

/// Talks to the daemon: sends one line, returns the answer lines.
pub fn socket_request(line: &str) -> Option<Vec<String>> {
    let path = crate::daemon::socket_path();
    let mut stream = UnixStream::connect(&path).ok()?;
    stream
        .write_all(format!("{}\n", line).as_bytes())
        .ok()?;
    let _ = stream.flush();
    let reader = BufReader::new(&stream);
    let mut answer = Vec::new();
    for line in reader.lines() {
        match line {
            Ok(line) => answer.push(line),
            Err(_) => break,
        }
    }
    Some(answer)
}

pub fn is_running() -> bool {
    socket_request("STATUS").is_some()
}

/// Prints the help.
pub fn help() {
    println!("Key Remapper Ultra {} - {}", kru_core::APP_VERSION, kru_core::BRANDING);
    println!();
    println!("USAGE: kru <command>");
    println!();
    println!("  run                    start the background daemon (needs the input");
    println!("                         access - the packages install the udev rule)");
    println!("  status                 daemon status: devices, active profiles");
    println!("  devices                list the input devices (vendor:product ids)");
    println!("  profiles [DEVICE]      list profiles (of one device identity)");
    println!("  keys DEVICE            all keys of a device (for profiles)");
    println!("  template DEVICE [NAME] auto generate a profile with every key of");
    println!("                         the device and its standard assignment");
    println!("  switch DEVICE PROFILE  activate a profile for a device");
    println!("  antilock DEVICE        toggle 'prevent mutual key lock'");
    println!("  export FOLDER          export every profile into a folder");
    println!("  import FOLDER          import profiles from a folder");
    println!("  reload                 tell the daemon to reload all profiles");
    println!("  stop                   stop the daemon (keys get their standard");
    println!("                         functions back, unless settings say otherwise)");
    println!("  version                print the version");
    println!();
    println!("DEVICE is the vendor:product identity in hex (1532:022b) or the");
    println!("/dev/input path. The GUI and the tray talk to the same daemon.");
}

/// Runs one command. Returns the process exit code.
pub fn main() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("help");
    match command {
        "run" | "daemon" => crate::daemon::run_daemon(),
        "version" | "--version" | "-V" => {
            println!("Key Remapper Ultra {}", kru_core::APP_VERSION);
            println!("{}", kru_core::BRANDING);
            0
        }
        "help" | "--help" | "-h" => {
            help();
            0
        }
        "status" => {
            match socket_request("STATUS") {
                Some(answer) => {
                    for line in answer {
                        println!("{}", line);
                    }
                    0
                }
                None => {
                    println!("The daemon is not running. Start it with: kru run");
                    1
                }
            }
        }
        "devices" => {
            match socket_request("DEVICES") {
                Some(answer) => {
                    println!("{:<22} {:<28} {:<10} {:<8} {}", "PATH", "NAME", "IDS", "TYPE", "KEYS");
                    for line in answer {
                        let parts: Vec<&str> = line.split('|').collect();
                        if parts.len() >= 5 {
                            println!("{:<22} {:<28} {:<10} {:<8} {}", parts[0], parts[1], parts[2], parts[3], parts[4]);
                        }
                    }
                    0
                }
                None => {
                    // Daemon not running: list directly.
                    println!("{:<22} {:<28} {:<10} {:<8} {}", "PATH", "NAME", "IDS", "TYPE", "KEYS");
                    for device in crate::linux::list_devices(true) {
                        println!(
                            "{:<22} {:<28} {:<10} {:<8} {}",
                            device.path,
                            device.name,
                            device.identity(),
                            if device.is_pointer { "pointer" } else { "keys" },
                            device.keys.len()
                        );
                    }
                    0
                }
            }
        }
        "profiles" => {
            let identity = args.get(1).map(String::as_str);
            let request = match identity {
                Some(identity) => format!("PROFILES {}", identity),
                None => "PROFILES".to_string(),
            };
            let answer = socket_request(&request).or_else(|| {
                let (store, _problems) = Store::load();
                let mut result = Vec::new();
                if let Some(identity) = identity {
                    for profile in store.profiles_for(identity) {
                        result.push(profile.name.clone());
                    }
                } else {
                    for name in store.profiles.keys() {
                        result.push(name.clone());
                    }
                }
                Some(result)
            });
            match answer {
                Some(list) if list.is_empty() => {
                    println!("No profiles yet. Create one with: kru template <device>");
                    0
                }
                Some(list) => {
                    for name in list {
                        println!("{}", name);
                    }
                    0
                }
                None => {
                    println!("The daemon is not running.");
                    1
                }
            }
        }
        "keys" => {
            let Some(identity) = args.get(1) else {
                eprintln!("usage: kru keys <device>");
                return 2;
            };
            let request = format!("LISTKEYS {}", identity);
            let answer = socket_request(&request).unwrap_or_default();
            if answer.is_empty() {
                // Direct scan when the daemon is off.
                if let Some(device) = crate::daemon::find_device(identity) {
                    for code in device.keys {
                        println!("{}", kru_core::keys::key_name(code));
                    }
                }
            } else {
                for line in answer {
                    println!("{}", line);
                }
            }
            0
        }
        "template" => {
            let Some(identity) = args.get(1) else {
                eprintln!("usage: kru template <device> [name]");
                return 2;
            };
            let name = args.get(2).cloned();
            // The daemon route (running device) or the direct route.
            let request = match &name {
                Some(name) => format!("TEMPLATE {} {}", identity, name),
                None => format!("TEMPLATE {}", identity),
            };
            if let Some(answer) = socket_request(&request) {
                let mut code = 0;
                for line in answer {
                    if line.starts_with("ERR") {
                        eprintln!("{}", line);
                        code = 1;
                    } else {
                        println!("{}", line);
                    }
                }
                return code;
            }
            match crate::daemon::find_device(identity) {
                Some(device) => {
                    let (mut store, _problems) = Store::load();
                    match store.make_template(&device, name) {
                        Ok(profile) => {
                            println!(
                                "Template \"{}\" created with {} keys ({}).",
                                profile.name,
                                profile.key_rules.len(),
                                crate::store::profile_dir().display()
                            );
                            0
                        }
                        Err(error) => {
                            eprintln!("This step failed: {}", error);
                            1
                        }
                    }
                }
                None => {
                    eprintln!("Device not found: {}", identity);
                    1
                }
            }
        }
        "switch" => {
            if args.len() < 3 {
                eprintln!("usage: kru switch <device> <profile>");
                return 2;
            }
            let request = format!("SWITCH {} {}", args[1], args[2]);
            match socket_request(&request) {
                Some(answer) => {
                    let mut code = 0;
                    for line in answer {
                        if line.starts_with("ERR") {
                            eprintln!("{}", line);
                            code = 1;
                        }
                    }
                    if code == 0 {
                        println!("Profile \"{}\" activated for {}.", args[2], args[1]);
                    }
                    code
                }
                None => {
                    println!("The daemon is not running - start it with: kru run");
                    1
                }
            }
        }
        "antilock" => {
            let Some(identity) = args.get(1) else {
                eprintln!("usage: kru antilock <device>");
                return 2;
            };
            match socket_request(&format!("ANTIBLOCK {} toggle", identity)) {
                Some(answer) => {
                    let mut code = 0;
                    for line in answer {
                        if line.starts_with("ERR") {
                            eprintln!("{}", line);
                            code = 1;
                        }
                    }
                    if code == 0 {
                        println!("Anti-lock toggled for {}.", identity);
                    }
                    code
                }
                None => {
                    println!("The daemon is not running - start it with: kru run");
                    1
                }
            }
        }
        "export" => {
            let Some(folder) = args.get(1) else {
                eprintln!("usage: kru export <folder>");
                return 2;
            };
            let (store, problems) = Store::load();
            for problem in problems {
                eprintln!("profile problem: {}", problem);
            }
            match store.export_all(folder) {
                Ok(count) => {
                    println!("{} profile(s) exported to {}.", count, folder);
                    0
                }
                Err(error) => {
                    eprintln!("Export failed: {}", error);
                    1
                }
            }
        }
        "import" => {
            let Some(folder) = args.get(1) else {
                eprintln!("usage: kru import <folder>");
                return 2;
            };
            let (mut store, _problems) = Store::load();
            match store.import_all(folder) {
                Ok(count) => {
                    println!("{} profile(s) imported from {}.", count, folder);
                    // Tell a running daemon to pick them up.
                    let _ = socket_request("RELOAD");
                    0
                }
                Err(error) => {
                    eprintln!("Import failed: {}", error);
                    1
                }
            }
        }
        "reload" => match socket_request("RELOAD") {
            Some(answer) => {
                for line in answer {
                    println!("{}", line);
                }
                0
            }
            None => {
                println!("The daemon is not running.");
                1
            }
        },
        "stop" => match socket_request("EXIT") {
            Some(answer) => {
                for line in answer {
                    println!("{}", line);
                }
                0
            }
            None => {
                println!("The daemon is not running.");
                1
            }
        },
        _ => {
            eprintln!("unknown command: {} (see 'kru help')", command);
            2
        }
    }
}

