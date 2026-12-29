// Made with Open Code (AI) for the world
//! The profile .txt format of Key Remapper Ultra.
//!
//! Profiles are plain text so they can be read, copied, versioned and
//! edited by hand. Layout:
//!
//! ```text
//! # Key Remapper Ultra profile v1
//! profile = Gaming
//! device = 1532:022B              # vendor:product of the device
//! device.name = Razer Tartarus V2
//! anti-lock = off                 # prevent mutual key lock
//!
//! # key rules: KEY = BEHAVIOUR [; BEHAVIOUR ...]
//! # behaviour = press:ACTION  or  hold:<milliseconds>:ACTION
//! a = key:left
//! d = hold:2000:profile:Media
//! btn_side = combo:leftctrl+w ; hold:1000:dpi:next
//!
//! # combo rules: KEY+KEY+... = press:ACTION / hold:<ms>:ACTION
//! leftctrl+g = text:gg
//!
//! [aliases]                       # own names for keys (shown in the GUI)
//! btn_side = Push-to-talk
//!
//! [dpi]                           # pointer speed steps
//! steps = 80,160,320,640,1280,2560,3000,3500,4000,4500,5000,5500,6000,6500,7000
//!
//! [per-app]                       # automatic profiles per running program
//! firefox = Browsing
//! default = keep                  # keep | hardware | <profile name>
//! ```
//!
//! A profile only ever loads for its device: matching is by
//! vendor:product, so the same device model on a second USB port or a
//! second identical device still matches (profiles are per PRODUCT,
//! not per plugged instance).

use std::collections::BTreeMap;
use std::fmt;

use crate::action::{parse_key_list, Action};
use crate::apprules::{AppRules, DefaultPolicy};
use crate::keys::{combo_label, key_code, key_name, KeyCode};

pub const DEFAULT_DPI_STEPS: &[u32] = &[80, 160, 320, 640, 1280, 2560, 3000, 3500, 4000, 4500, 5000, 5500, 6000, 6500, 7000];

/// How a device is identified: USB/HID vendor and product id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceMatch {
    pub vendor: u16,
    pub product: u16,
    pub name: String,
}

impl fmt::Display for DeviceMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04x}:{:04x}", self.vendor, self.product)
    }
}

impl DeviceMatch {
    /// Parses "vendor:product" in HEX (the usual USB id notation) with
    /// an optional friendly name after a pipe.
    pub fn parse(text: &str) -> Option<DeviceMatch> {
        let text = text.trim();
        let (ids, name) = match text.split_once('|') {
            Some((ids, name)) => (ids.trim(), name.trim().to_string()),
            None => (text, String::new()),
        };
        let mut parts = ids.split(':');
        let vendor = u16::from_str_radix(parts.next()?.trim(), 16).ok()?;
        let product = u16::from_str_radix(parts.next()?.trim(), 16).ok()?;
        Some(DeviceMatch { vendor, product, name })
    }
}

/// One behaviour of one key: what happens on a plain press or after
/// holding the key for `hold_ms` milliseconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Behavior {
    /// None = plain press, Some(ms) = hold trigger.
    pub hold_ms: Option<u64>,
    pub action: Action,
}

/// A rule for a key combination (two or more keys together).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComboRule {
    pub keys: Vec<KeyCode>,
    pub hold_ms: Option<u64>,
    pub action: Action,
}

/// A complete profile for one device product.
#[derive(Debug, Clone)]
pub struct Profile {
    pub name: String,
    pub device: DeviceMatch,
    /// "Prevent mutual key lock" for this device (default off).
    pub anti_lock: bool,
    /// Rules per single key. Several behaviours per key are allowed.
    pub key_rules: BTreeMap<KeyCode, Vec<Behavior>>,
    /// Rules for key combinations.
    pub combo_rules: Vec<ComboRule>,
    /// Pointer speed ("DPI") steps for this device.
    pub dpi_steps: Vec<u32>,
    /// Own names for keys (shown in the GUI instead of the code names).
    pub aliases: BTreeMap<KeyCode, String>,
    /// Per-program automatic profiles.
    pub app_rules: AppRules,
}

impl Default for Profile {
    fn default() -> Self {
        Profile {
            name: String::new(),
            device: DeviceMatch { vendor: 0, product: 0, name: String::new() },
            anti_lock: false,
            key_rules: BTreeMap::new(),
            combo_rules: Vec::new(),
            dpi_steps: DEFAULT_DPI_STEPS.to_vec(),
            aliases: BTreeMap::new(),
            app_rules: AppRules::default(),
        }
    }
}

impl Profile {
    /// The default file name of a profile: the profile name as a slug.
    pub fn file_name(&self) -> String {
        let mut slug: String = self
            .name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        slug = slug.trim_matches('-').to_string();
        if slug.is_empty() {
            slug = "profile".to_string();
        }
        format!("{}.txt", slug.to_ascii_lowercase())
    }

    /// Parses a profile from its .txt text.
    pub fn parse(text: &str) -> Result<Profile, String> {
        let mut profile = Profile::default();
        let mut section = String::new();
        for (index, raw) in text.lines().enumerate() {
            let line_no = index + 1;
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_ascii_lowercase();
                continue;
            }
            let (left, right) = match line.split_once('=') {
                Some((left, right)) => (left.trim(), right.trim()),
                None => {
                    return Err(format!("line {}: expected 'name = value', found '{}'", line_no, line));
                }
            };
            match section.as_str() {
                "" => profile.parse_main_rule(left, right, line_no)?,
                "aliases" => {
                    let code = key_code(left)
                        .ok_or_else(|| format!("line {}: unknown key '{}'", line_no, left))?;
                    profile.aliases.insert(code, right.to_string());
                }
                "dpi" => {
                    if left.eq_ignore_ascii_case("steps") {
                        let steps: Vec<u32> = right
                            .split(',')
                            .filter_map(|part| part.trim().parse::<u32>().ok())
                            .filter(|step| *step > 0)
                            .collect();
                        if !steps.is_empty() {
                            profile.dpi_steps = steps;
                        }
                    }
                }
                "per-app" => profile.parse_app_rule(left, right, line_no)?,
                other => return Err(format!("line {}: unknown section [{}]", line_no, other)),
            }
        }
        if profile.name.is_empty() {
            return Err("the profile has no name ('profile = ...')".to_string());
        }
        if profile.device.vendor == 0 && profile.device.product == 0 {
            return Err("the profile has no device ('device = vendor:product')".to_string());
        }
        Ok(profile)
    }

    fn parse_main_rule(&mut self, left: &str, right: &str, line_no: usize) -> Result<(), String> {
        // Header fields.
        if left.eq_ignore_ascii_case("profile") {
            self.name = right.to_string();
            return Ok(());
        }
        if left.eq_ignore_ascii_case("device") {
            self.device = DeviceMatch::parse(right)
                .ok_or_else(|| format!("line {}: device must look like 1532:022b", line_no))?;
            return Ok(());
        }
        if left.eq_ignore_ascii_case("device.name") {
            self.device.name = right.to_string();
            return Ok(());
        }
        if left.eq_ignore_ascii_case("anti-lock") || left.eq_ignore_ascii_case("antilock") {
            self.anti_lock = matches!(
                right.trim().to_ascii_lowercase().as_str(),
                "on" | "true" | "yes" | "1"
            );
            return Ok(());
        }
        // A '+' on the left side makes it a combination rule.
        if left.contains('+') {
            let keys = parse_key_list(left)
                .ok_or_else(|| format!("line {}: unknown key in '{}'", line_no, left))?;
            if keys.len() < 2 {
                return Err(format!("line {}: a combination needs at least two keys", line_no));
            }
            let (hold_ms, action) = parse_behavior(right)
                .ok_or_else(|| format!("line {}: cannot read the action '{}'", line_no, right))?;
            self.combo_rules.push(ComboRule { keys, hold_ms, action });
            return Ok(());
        }
        // A single key rule; several behaviours separated by ';'.
        let code = key_code(left)
            .ok_or_else(|| format!("line {}: unknown key '{}'", line_no, left))?;
        let mut behaviors = Vec::new();
        for part in right.split(';') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let (hold_ms, action) = parse_behavior(part)
                .ok_or_else(|| format!("line {}: cannot read the action '{}'", line_no, part))?;
            behaviors.push(Behavior { hold_ms, action });
        }
        if behaviors.is_empty() {
            return Err(format!("line {}: the key '{}' has no action", line_no, left));
        }
        self.key_rules.insert(code, behaviors);
        Ok(())
    }

    fn parse_app_rule(&mut self, left: &str, right: &str, line_no: usize) -> Result<(), String> {
        if left.eq_ignore_ascii_case("default") {
            self.app_rules.default = DefaultPolicy::parse(right)
                .ok_or_else(|| format!("line {}: default must be keep, hardware or a profile name", line_no))?;
            return Ok(());
        }
        self.app_rules
            .rules
            .push((left.trim().to_ascii_lowercase(), right.trim().to_string()));
        Ok(())
    }

    /// Writes the profile back into the .txt format.
    pub fn serialize(&self) -> String {
        let mut text = String::new();
        text.push_str("# Key Remapper Ultra profile v1\n");
        text.push_str(&format!("profile = {}\n", self.name));
        text.push_str(&format!("device = {}\n", self.device));
        if !self.device.name.is_empty() {
            text.push_str(&format!("device.name = {}\n", self.device.name));
        }
        text.push_str(&format!("anti-lock = {}\n", if self.anti_lock { "on" } else { "off" }));
        text.push('\n');
        if !self.key_rules.is_empty() {
            text.push_str("# key rules\n");
            for (code, behaviors) in &self.key_rules {
                let joined: Vec<String> =
                    behaviors.iter().map(|b| behavior_text(b)).collect();
                text.push_str(&format!("{} = {}\n", key_name(*code), joined.join(" ; ")));
            }
            text.push('\n');
        }
        if !self.combo_rules.is_empty() {
            text.push_str("# combination rules\n");
            for rule in &self.combo_rules {
                let behavior = Behavior { hold_ms: rule.hold_ms, action: rule.action.clone() };
                text.push_str(&format!("{} = {}\n", combo_label(&rule.keys), behavior_text(&behavior)));
            }
            text.push('\n');
        }
        if !self.aliases.is_empty() {
            text.push_str("[aliases]\n");
            for (code, alias) in &self.aliases {
                text.push_str(&format!("{} = {}\n", key_name(*code), alias));
            }
            text.push('\n');
        }
        text.push_str("[dpi]\n");
        let steps: Vec<String> = self.dpi_steps.iter().map(|s| s.to_string()).collect();
        text.push_str(&format!("steps = {}\n", steps.join(",")));
        text.push('\n');
        text.push_str("[per-app]\n");
        for (process, profile) in &self.app_rules.rules {
            text.push_str(&format!("{} = {}\n", process, profile));
        }
        text.push_str(&format!("default = {}\n", self.app_rules.default.serialize()));
        text.push('\n');
        text
    }

    /// Builds the display name of a key (alias first, code name second).
    pub fn key_label(&self, code: KeyCode) -> String {
        self.aliases
            .get(&code)
            .cloned()
            .unwrap_or_else(|| key_name(code))
    }
}

/// `press:ACTION` or `hold:<ms>:ACTION` (a bare `ACTION` means press).
fn parse_behavior(text: &str) -> Option<(Option<u64>, Action)> {
    let text = text.trim();
    let lower = text.to_ascii_lowercase();
    if let Some(_rest) = lower.strip_prefix("hold:") {
        let rest_original = &text[5..];
        let (ms_text, action_text) = rest_original.split_once(':')?;
        let ms = ms_text.trim().parse::<u64>().ok()?;
        let action = Action::parse(action_text.trim())?;
        return Some((Some(ms), action));
    }
    if let Some(_rest) = lower.strip_prefix("press:") {
        let action = Action::parse(&text[6..])?;
        return Some((None, action));
    }
    let action = Action::parse(text)?;
    Some((None, action))
}

fn behavior_text(behavior: &Behavior) -> String {
    match behavior.hold_ms {
        Some(ms) => format!("hold:{}:{}", ms, behavior.action.serialize()),
        None => format!("press:{}", behavior.action.serialize()),
    }
}

/// Generates a template profile: every given key is listed with its
/// standard (identity) assignment and an empty alias line to fill in.
/// The daemon calls this after reading the device capabilities - when
/// that reading fails, the daemon reports the failure instead.
pub fn template(device: &DeviceMatch, keys: &[KeyCode], name: &str) -> Profile {
    let mut profile = Profile {
        name: name.to_string(),
        device: device.clone(),
        ..Profile::default()
    };
    for code in keys {
        // Identity mapping: the template shows every key with its
        // default behaviour so the user edits from a complete list.
        profile.key_rules.insert(
            *code,
            vec![Behavior { hold_ms: None, action: Action::Key(*code) }],
        );
    }
    profile
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# Key Remapper Ultra profile v1\n\
        profile = Gaming\n\
        device = 1532:022B | Razer Tartarus V2\n\
        anti-lock = on\n\
        a = key:left\n\
        d = press:key:right ; hold:2000:profile:Media\n\
        btn_side = combo:leftctrl+w\n\
        leftctrl+g = text:gg\n\
        leftshift+leftalt+f1 = hold:1000:command:flameshot gui\n\
        [aliases]\n\
        btn_side = Push-to-talk\n\
        [dpi]\n\
        steps = 80,160,320,640,1280,2560,3000,3500,4000,4500,5000,5500,6000,6500,7000\n\
        [per-app]\n\
        firefox = Browsing\n\
        default = hardware\n";

    #[test]
    fn parse_and_serialize() {
        let profile = Profile::parse(SAMPLE).expect("valid profile");
        assert_eq!(profile.name, "Gaming");
        assert_eq!(profile.device.vendor, 0x1532);
        assert_eq!(profile.device.product, 0x022b);
        assert_eq!(profile.device.name, "Razer Tartarus V2");
        assert!(profile.anti_lock);
        assert_eq!(profile.key_rules[&30][0].action, Action::Key(105)); // a = left
        assert_eq!(profile.key_rules[&32].len(), 2);
        assert_eq!(profile.key_rules[&32][1].hold_ms, Some(2000));
        assert_eq!(profile.combo_rules.len(), 2);
        assert_eq!(profile.combo_rules[1].hold_ms, Some(1000));
        assert_eq!(profile.aliases[&275], "Push-to-talk");
        assert_eq!(profile.dpi_steps, DEFAULT_DPI_STEPS.to_vec());
        assert_eq!(profile.app_rules.default, DefaultPolicy::Hardware);
        assert_eq!(profile.app_rules.rules[0].0, "firefox");

        // Roundtrip: parse(serialize(p)) == p for everything we track.
        let text = profile.serialize();
        let again = Profile::parse(&text).expect("serialize is parsable");
        assert_eq!(again.name, profile.name);
        assert_eq!(again.device, profile.device);
        assert_eq!(again.anti_lock, profile.anti_lock);
        assert_eq!(again.key_rules, profile.key_rules);
        assert_eq!(again.combo_rules, profile.combo_rules);
        assert_eq!(again.aliases, profile.aliases);
        assert_eq!(again.dpi_steps, profile.dpi_steps);
        assert_eq!(again.app_rules.default, profile.app_rules.default);
    }

    #[test]
    fn missing_parts_are_errors() {
        assert!(Profile::parse("a = key:b\n").is_err()); // no name/device
        assert!(Profile::parse("profile = X\ndevice = 1:2\nbogus line\n").is_err());
        assert!(Profile::parse("profile = X\ndevice = 1:2\nunknownkey = key:b\n").is_err());
    }

    #[test]
    fn file_names() {
        let mut profile = Profile::default();
        profile.name = "Gaming Setup".to_string();
        assert_eq!(profile.file_name(), "gaming-setup.txt");
        profile.name = String::new();
        assert_eq!(profile.file_name(), "profile.txt");
    }

    #[test]
    fn templates() {
        let device = DeviceMatch { vendor: 1, product: 2, name: "Dev".into() };
        let profile = template(&device, &[30, 31, 272], "Dev Default");
        assert_eq!(profile.key_rules.len(), 3);
        assert_eq!(profile.key_rules[&30][0].action, Action::Key(30));
        let text = profile.serialize();
        assert!(text.contains("a = press:key:a"));
    }
}
