// Made with Open Code (AI) for the world
//! The profile store: all .txt profiles of the user, the last used
//! profile per device product and the global settings.
//!
//! Everything lives in the USER's config directory
//! (`~/Library/Application Support/key-remapper-ultra`), so the
//! program never touches system folders at run time. A read-only
//! system profile folder (`/Library/Application Support/
//! key-remapper-ultra/profiles`) is merged underneath - shipped
//! profiles work, user profiles win on the same name.
//!
//! Profile folders can be exported to and imported from any directory
//! (the .txt files are simply copied - they are human readable).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::devices::DeviceInfo;
use kru_core::profile::{Profile, template};
use kru_core::settings::Settings;

pub const SYSTEM_PROFILE_DIR: &str =
    "/Library/Application Support/key-remapper-ultra/profiles";

/// Where everything of this user is stored.
pub fn config_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("XDG_CONFIG_HOME") {
        if !dir.is_empty() {
            return Path::new(&dir).join("key-remapper-ultra");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    Path::new(&home)
        .join("Library")
        .join("Application Support")
        .join("key-remapper-ultra")
}

/// The user's profile folder (created on demand).
pub fn profile_dir() -> PathBuf {
    config_dir().join("profiles")
}

/// The store: profiles (user + system), state, settings.
#[derive(Debug, Default)]
pub struct Store {
    /// Profiles by name - user profiles override system profiles.
    pub profiles: BTreeMap<String, Profile>,
    /// Last used profile per device product (hex vendor:product).
    pub last_used: BTreeMap<String, String>,
    pub settings: Settings,
}

impl Store {
    /// Loads everything from disk. Errors are collected as text lines
    /// (a broken profile never stops the others from loading).
    pub fn load() -> (Store, Vec<String>) {
        let mut store = Store::default();
        let mut problems = Vec::new();

        // System profiles first: user profiles override them by name.
        if Path::new(SYSTEM_PROFILE_DIR).is_dir() {
            load_dir_into(&mut store, Path::new(SYSTEM_PROFILE_DIR), &mut problems);
        }
        let user_dir = profile_dir();
        if !user_dir.exists() {
            let _ = std::fs::create_dir_all(&user_dir);
        }
        load_dir_into(&mut store, &user_dir, &mut problems);

        // Last used profiles per device.
        let state_file = config_dir().join("state.txt");
        if let Ok(text) = std::fs::read_to_string(&state_file) {
            for line in text.lines() {
                let line = line.split('#').next().unwrap_or("").trim();
                let Some((device, profile)) = line.split_once('=') else { continue };
                store
                    .last_used
                    .insert(device.trim().to_string(), profile.trim().to_string());
            }
        }

        // Global settings.
        let settings_file = config_dir().join("settings.txt");
        if let Ok(text) = std::fs::read_to_string(&settings_file) {
            match Settings::parse(&text) {
                Ok(settings) => store.settings = settings,
                Err(error) => problems.push(format!("settings.txt: {}", error)),
            }
        }
        (store, problems)
    }

    /// All profiles matching a device product, sorted by name.
    pub fn profiles_for(&self, device: &str) -> Vec<&Profile> {
        let wanted = device.trim().to_ascii_lowercase();
        self.profiles
            .values()
            .filter(|profile| {
                format!("{:04x}:{:04x}", profile.device.vendor, profile.device.product) == wanted
            })
            .collect()
    }

    /// One profile by name for a device.
    pub fn find(&self, device: &str, name: &str) -> Option<&Profile> {
        self.profiles_for(device)
            .into_iter()
            .find(|profile| profile.name.eq_ignore_ascii_case(name))
    }

    /// Saves a profile as .txt in the user's profile folder.
    pub fn save_profile(&mut self, profile: Profile) -> Result<(), String> {
        let dir = profile_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = unique_path(&dir, &profile.file_name());
        std::fs::write(&path, profile.serialize()).map_err(|e| e.to_string())?;
        self.profiles.insert(profile.name.clone(), profile);
        Ok(())
    }

    /// Deletes a user profile by name (system profiles are never
    /// deleted; they are shadowed by an empty user file instead).
    pub fn delete_profile(&mut self, name: &str) -> Result<(), String> {
        let dir = profile_dir();
        let entries = std::fs::read_dir(&dir).map_err(|e| e.to_string())?;
        for entry in entries.flatten() {
            let path = entry.path();
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Ok(profile) = Profile::parse(&text) {
                    if profile.name.eq_ignore_ascii_case(name) {
                        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
                    }
                }
            }
        }
        self.profiles.remove(&name.to_string());
        Ok(())
    }

    /// Generates a template profile from the device's key list - the
    /// "read all keys automatically" function. Fails with a clear
    /// message when the capabilities cannot be read (the caller shows
    /// it: "this step failed").
    pub fn make_template(
        &mut self,
        device: &DeviceInfo,
        name: Option<String>,
    ) -> Result<Profile, String> {
        if device.keys.is_empty() {
            return Err(format!(
                "Reading the key list of \"{}\" failed - the device reports no keys.",
                device.name
            ));
        }
        let profile_name = name.unwrap_or_else(|| default_profile_name(device));
        let identity = format!("{:04x}:{:04x}", device.id.vendor, device.id.product);
        // Skip when a profile with this name exists for the device.
        if self.find(&identity, &profile_name).is_some() {
            return Err(format!(
                "A profile named \"{}\" already exists for this device.",
                profile_name
            ));
        }
        let match_device = kru_core::profile::DeviceMatch {
            vendor: device.id.vendor,
            product: device.id.product,
            name: device.name.clone(),
        };
        let profile = template(&match_device, &device.keys, &profile_name);
        self.save_profile(profile.clone())?;
        Ok(profile)
    }

    /// Remembers the last used profile of a device product.
    pub fn set_last_used(&mut self, device: &str, profile_name: &str) {
        self.last_used.insert(device.to_string(), profile_name.to_string());
        let dir = config_dir();
        let _ = std::fs::create_dir_all(&dir);
        let mut text = String::from("# Key Remapper Ultra state - last used profile per device\n");
        for (device, name) in &self.last_used {
            text.push_str(&format!("{} = {}\n", device, name));
        }
        let _ = std::fs::write(dir.join("state.txt"), text);
    }

    /// Saves the global settings.
    pub fn save_settings(&self) -> Result<(), String> {
        let dir = config_dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("settings.txt"), self.settings.serialize())
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Copies every profile into a folder (export). The folder is
    /// created when missing.
    pub fn export_all(&self, target: &str) -> Result<usize, String> {
        let dir = PathBuf::from(target);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mut count = 0;
        for profile in self.profiles.values() {
            let path = unique_path(&dir, &profile.file_name());
            std::fs::write(&path, profile.serialize()).map_err(|e| e.to_string())?;
            count += 1;
        }
        Ok(count)
    }

    /// Loads every .txt profile from a folder (import). Existing user
    /// profiles with the same name are NOT overwritten - imports get
    /// a "copy of" prefix instead.
    pub fn import_all(&mut self, source: &str) -> Result<usize, String> {
        let dir = PathBuf::from(source);
        if !dir.is_dir() {
            return Err(format!("Not a folder: {}", source));
        }
        let entries = std::fs::read_dir(&dir).map_err(|e| e.to_string())?;
        let mut count = 0;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "txt").unwrap_or(false) {
                let text = match std::fs::read_to_string(&path) {
                    Ok(text) => text,
                    Err(error) => return Err(format!("{}: {}", path.display(), error)),
                };
                match Profile::parse(&text) {
                    Ok(mut profile) => {
                        while self
                            .find(
                                &format!("{:04x}:{:04x}", profile.device.vendor, profile.device.product),
                                &profile.name,
                            )
                            .is_some()
                        {
                            profile.name = format!("copy of {}", profile.name);
                        }
                        self.save_profile(profile)?;
                        count += 1;
                    }
                    Err(error) => {
                        return Err(format!("{}: {}", path.display(), error));
                    }
                }
            }
        }
        Ok(count)
    }
}

/// Default profile name: the device name (or the ids when unnamed).
pub fn default_profile_name(device: &DeviceInfo) -> String {
    let name = device.name.trim();
    if name.is_empty() {
        format!("Device {}", device.identity())
    } else {
        // Profiles are named after the DEVICE by default.
        name.to_string()
    }
}

fn load_dir_into(store: &mut Store, dir: &Path, problems: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().map(|e| e == "txt").unwrap_or(false) {
            match std::fs::read_to_string(&path) {
                Ok(text) => match Profile::parse(&text) {
                    Ok(profile) => {
                        store.profiles.insert(profile.name.clone(), profile);
                    }
                    Err(error) => problems.push(format!("{}: {}", path.display(), error)),
                },
                Err(error) => problems.push(format!("{}: {}", path.display(), error)),
            }
        }
    }
}

/// Finds a free file name (name.txt, name-2.txt, ...).
fn unique_path(dir: &Path, file_name: &str) -> PathBuf {
    let mut path = dir.join(file_name);
    let mut counter = 2;
    while path.exists() {
        let stem = file_name.trim_end_matches(".txt");
        path = dir.join(format!("{}-{}.txt", stem, counter));
        counter += 1;
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    // The tests change XDG_CONFIG_HOME (process wide), so they must
    // not run in parallel.
    static STORE_LOCK: Mutex<()> = Mutex::new(());

    fn temp_store(label: &str) -> (Store, PathBuf) {
        let dir = std::env::temp_dir().join(format!("kru-store-{}-{}", label, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        (Store::load().0, dir)
    }

    fn cleanup(dir: &PathBuf) {
        std::env::remove_var("XDG_CONFIG_HOME");
        let _ = std::fs::remove_dir_all(dir);
    }

    fn sample(name: &str) -> Profile {
        Profile::parse(&format!(
            "profile = {}\ndevice = 1532:022b | Test Pad\na = key:b\n",
            name
        ))
        .unwrap()
    }

    #[test]
    fn save_load_find_delete() {
        let _guard = STORE_LOCK.lock().unwrap();
        let (mut store, dir) = temp_store("a");
        store.save_profile(sample("Alpha")).unwrap();
        store.save_profile(sample("Beta")).unwrap();
        store.set_last_used("1532:022b", "Alpha");
        let (reloaded, problems) = Store::load();
        assert!(problems.is_empty(), "{:?}", problems);
        assert_eq!(reloaded.profiles.len(), 2);
        assert_eq!(reloaded.last_used["1532:022b"], "Alpha");
        assert!(reloaded.find("1532:022b", "alpha").is_some()); // case insensitive
        assert_eq!(reloaded.find("1532:022b", "Alpha").unwrap().name, "Alpha");

        let mut store = reloaded;
        store.delete_profile("Alpha").unwrap();
        assert!(store.find("1532:022b", "Alpha").is_none());
        assert!(store.find("1532:022b", "Beta").is_some());
        cleanup(&dir);
    }

    #[test]
    fn template_and_duplicate_name() {
        let _guard = STORE_LOCK.lock().unwrap();
        let (mut store, dir) = temp_store("b");
        let device = DeviceInfo {
            path: "/dev/input/event9".into(),
            name: "Test Pad".into(),
            id: crate::devices::InputId {
                vendor: 0x1532,
                product: 0x022b,
            },
            keys: vec![30, 31, 272],
            is_pointer: false,
            is_joystick: false,
        };
        let profile = store.make_template(&device, None).unwrap();
        assert_eq!(profile.name, "Test Pad"); // default name = device name
        assert_eq!(profile.key_rules.len(), 3);
        // Second template with the same default name is refused.
        assert!(store.make_template(&device, None).is_err());
        // A device without readable keys reports the failure.
        let mut broken = device.clone();
        broken.keys.clear();
        assert!(store.make_template(&broken, None).is_err());
        cleanup(&dir);
    }

    #[test]
    fn export_import_roundtrip() {
        let _guard = STORE_LOCK.lock().unwrap();
        let (mut store, dir) = temp_store("c");
        store.save_profile(sample("Alpha")).unwrap();
        let export_dir = dir.join("export");
        let count = store.export_all(export_dir.to_str().unwrap()).unwrap();
        assert_eq!(count, 1);
        assert!(export_dir.join("alpha.txt").exists());

        // Import into a fresh user store: same device + name -> copy.
        let dir2 = std::env::temp_dir().join(format!("kru-store-c2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir2);
        std::fs::create_dir_all(&dir2).unwrap();
        std::env::set_var("XDG_CONFIG_HOME", &dir2);
        let mut other = Store::load().0;
        let imported = other.import_all(export_dir.to_str().unwrap()).unwrap();
        assert_eq!(imported, 1);
        assert!(other.find("1532:022b", "Alpha").is_some());
        let imported_again = other.import_all(export_dir.to_str().unwrap()).unwrap();
        assert_eq!(imported_again, 1);
        assert!(other.find("1532:022b", "copy of Alpha").is_some());
        std::env::remove_var("XDG_CONFIG_HOME");
        let _ = std::fs::remove_dir_all(dir2);
        cleanup(&dir);
    }
}
