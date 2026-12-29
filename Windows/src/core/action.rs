// Made with Open Code (AI) for the world
//! What a mapped key DOES - the action catalogue.
//!
//! One action is emitted per trigger (a plain press, a hold that
//! reached its threshold, a completed key combination). The daemon
//! turns [`Action`] values into uinput writes, subprocess starts,
//! profile switches or notifications.

use crate::keys::{combo_label, key_code, KeyCode};

/// Scroll wheel / mouse wheel directions (the standard wheel
/// functions plus the horizontal wheel).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollDir {
    Up,
    Down,
    Left,
    Right,
    Click,
}

impl ScrollDir {
    pub fn parse(text: &str) -> Option<ScrollDir> {
        Some(match text.trim().to_ascii_lowercase().as_str() {
            "up" => ScrollDir::Up,
            "down" => ScrollDir::Down,
            "left" => ScrollDir::Left,
            "right" => ScrollDir::Right,
            "click" | "middle" | "wheelclick" => ScrollDir::Click,
            _ => return None,
        })
    }
    pub fn label(self) -> &'static str {
        match self {
            ScrollDir::Up => "scroll up",
            ScrollDir::Down => "scroll down",
            ScrollDir::Left => "scroll left",
            ScrollDir::Right => "scroll right",
            ScrollDir::Click => "wheel click",
        }
    }
}

/// Joystick / gamepad output directions. These are mapped onto the
/// axes of the virtual device (left stick moves, dpad directions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoyDir {
    Up,
    Down,
    Left,
    Right,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

impl JoyDir {
    pub fn parse(text: &str) -> Option<JoyDir> {
        Some(match text.trim().to_ascii_lowercase().replace([' ', '-'], "").as_str() {
            "up" => JoyDir::Up,
            "down" => JoyDir::Down,
            "left" => JoyDir::Left,
            "right" => JoyDir::Right,
            "upleft" => JoyDir::UpLeft,
            "upright" => JoyDir::UpRight,
            "downleft" => JoyDir::DownLeft,
            "downright" => JoyDir::DownRight,
            _ => return None,
        })
    }
    /// The horizontal/vertical share of the direction, each -1/0/+1.
    pub fn axes(self) -> (i32, i32) {
        match self {
            JoyDir::Up => (0, -1),
            JoyDir::Down => (0, 1),
            JoyDir::Left => (-1, 0),
            JoyDir::Right => (1, 0),
            JoyDir::UpLeft => (-1, -1),
            JoyDir::UpRight => (1, -1),
            JoyDir::DownLeft => (-1, 1),
            JoyDir::DownRight => (1, 1),
        }
    }
}

/// Pointer speed ("DPI") operations. The steps are the profile's
/// pointer-speed ladder; `Next` climbs one step up and wraps around
/// to the lowest step after the highest one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DpiOp {
    Next,
    Set(usize),
}

/// One action, as written in a profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// No action (used for "disable this key").
    None,
    /// Presses and releases a single key (letters, digits, symbols).
    Key(KeyCode),
    /// Presses a whole key combination, e.g. ctrl+c.
    Combo(Vec<KeyCode>),
    /// Types a fixed text.
    Text(String),
    /// A standard wheel function.
    Scroll(ScrollDir),
    /// A joystick / gamepad direction on the virtual device.
    Joystick(JoyDir),
    /// Loads another profile for THIS device.
    Profile(String),
    /// Changes the pointer speed ("DPI") of this device.
    Dpi(DpiOp),
    /// Toggles "prevent mutual key lock" for this device.
    ToggleAntiLock,
    /// Starts a program (the string is one argv line).
    Program(String),
    /// Opens a file with the desktop default application.
    File(String),
    /// Runs a script.
    Script(String),
    /// Runs a shell command.
    Command(String),
    /// Emits a freely defined key or combination (custom input).
    Custom(Vec<KeyCode>),
}

impl Action {
    /// Parses the action part of a rule: `key:b`, `combo:ctrl+c`,
    /// `text:Hello`, `dpi:next`, ... Returns None for unknown verbs.
    pub fn parse(text: &str) -> Option<Action> {
        let text = text.trim();
        if text.is_empty() {
            return Some(Action::None);
        }
        let (verb, rest) = match text.split_once(':') {
            Some((verb, rest)) => (verb.trim().to_ascii_lowercase(), rest),
            None => (text.to_ascii_lowercase(), ""),
        };
        match verb.as_str() {
            "none" | "disabled" => Some(Action::None),
            // Bare key name without a verb: "a = b" means "b = press:key:b".
            "key" | "press" => key_code(rest.trim()).map(Action::Key),
            "combo" | "keys" => {
                let keys = parse_key_list(rest)?;
                if keys.is_empty() {
                    None
                } else {
                    Some(Action::Combo(keys))
                }
            }
            "text" | "string" => Some(Action::Text(rest.to_string())),
            "scroll" | "wheel" => ScrollDir::parse(rest).map(Action::Scroll),
            "joystick" | "joy" | "stick" => JoyDir::parse(rest).map(Action::Joystick),
            "profile" | "switch" => {
                let name = rest.trim();
                if name.is_empty() {
                    None
                } else {
                    Some(Action::Profile(name.to_string()))
                }
            }
            "dpi" | "speed" => {
                if rest.trim().eq_ignore_ascii_case("next") || rest.trim().is_empty() {
                    Some(Action::Dpi(DpiOp::Next))
                } else {
                    rest.trim().parse::<usize>().ok().map(|n| Action::Dpi(DpiOp::Set(n)))
                }
            }
            "antilock" | "preventlock" => Some(Action::ToggleAntiLock),
            "program" | "app" | "start" => {
                let line = rest.trim();
                if line.is_empty() {
                    None
                } else {
                    Some(Action::Program(line.to_string()))
                }
            }
            "file" | "open" => {
                let line = rest.trim();
                if line.is_empty() {
                    None
                } else {
                    Some(Action::File(line.to_string()))
                }
            }
            "script" => {
                let line = rest.trim();
                if line.is_empty() {
                    None
                } else {
                    Some(Action::Script(line.to_string()))
                }
            }
            "command" | "cmd" | "exec" | "run" => {
                let line = rest.trim();
                if line.is_empty() {
                    None
                } else {
                    Some(Action::Command(line.to_string()))
                }
            }
            "custom" | "input" => {
                let keys = parse_key_list(rest)?;
                if keys.is_empty() {
                    None
                } else {
                    Some(Action::Custom(keys))
                }
            }
            // A single bare key name is also accepted ("a = b").
            _ => key_code(text).map(Action::Key),
        }
    }

    /// Human readable form (for the GUI, notifications and errors).
    pub fn label(&self) -> String {
        match self {
            Action::None => "disabled".to_string(),
            Action::Key(code) => crate::keys::key_name(*code),
            Action::Combo(keys) | Action::Custom(keys) => combo_label(keys),
            Action::Text(text) => format!("text \"{}\"", text),
            Action::Scroll(dir) => dir.label().to_string(),
            Action::Joystick(dir) => format!("joystick {:?}", dir),
            Action::Profile(name) => format!("switch to profile \"{}\"", name),
            Action::Dpi(DpiOp::Next) => "pointer speed: next step".to_string(),
            Action::Dpi(DpiOp::Set(n)) => format!("pointer speed: step {}", n),
            Action::ToggleAntiLock => "toggle anti-lock".to_string(),
            Action::Program(line) => format!("program \"{}\"", line),
            Action::File(path) => format!("open file \"{}\"", path),
            Action::Script(path) => format!("script \"{}\"", path),
            Action::Command(line) => format!("command \"{}\"", line),
        }
    }

    /// Writes the action back into the profile format.
    pub fn serialize(&self) -> String {
        match self {
            Action::None => "none".to_string(),
            Action::Key(code) => format!("key:{}", crate::keys::key_name(*code)),
            Action::Combo(keys) => format!("combo:{}", combo_label(keys)),
            Action::Text(text) => format!("text:{}", text),
            Action::Scroll(dir) => format!(
                "scroll:{}",
                match dir {
                    ScrollDir::Up => "up",
                    ScrollDir::Down => "down",
                    ScrollDir::Left => "left",
                    ScrollDir::Right => "right",
                    ScrollDir::Click => "click",
                }
            ),
            Action::Joystick(dir) => format!(
                "joystick:{}",
                match dir {
                    JoyDir::Up => "up",
                    JoyDir::Down => "down",
                    JoyDir::Left => "left",
                    JoyDir::Right => "right",
                    JoyDir::UpLeft => "upleft",
                    JoyDir::UpRight => "upright",
                    JoyDir::DownLeft => "downleft",
                    JoyDir::DownRight => "downright",
                }
            ),
            Action::Profile(name) => format!("profile:{}", name),
            Action::Dpi(DpiOp::Next) => "dpi:next".to_string(),
            Action::Dpi(DpiOp::Set(n)) => format!("dpi:{}", n),
            Action::ToggleAntiLock => "antilock:toggle".to_string(),
            Action::Program(line) => format!("program:{}", line),
            Action::File(path) => format!("file:{}", path),
            Action::Script(path) => format!("script:{}", path),
            Action::Command(line) => format!("command:{}", line),
            Action::Custom(keys) => format!("custom:{}", combo_label(keys)),
        }
    }
}

/// Splits "leftctrl + g" into key codes.
pub fn parse_key_list(text: &str) -> Option<Vec<KeyCode>> {
    let mut keys = Vec::new();
    for part in text.split('+') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        match key_code(part) {
            Some(code) => keys.push(code),
            None => return None,
        }
    }
    Some(keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_actions() {
        assert_eq!(Action::parse("key:b"), Some(Action::Key(48)));
        assert_eq!(Action::parse("b"), Some(Action::Key(48)));
        assert_eq!(Action::parse("KEY_B"), Some(Action::Key(48)));
        assert_eq!(Action::parse("combo:leftctrl+w"), Some(Action::Combo(vec![29, 17])));
        assert_eq!(Action::parse("text:Hello world"), Some(Action::Text("Hello world".into())));
        assert_eq!(Action::parse("scroll:up"), Some(Action::Scroll(ScrollDir::Up)));
        assert_eq!(Action::parse("wheel:click"), Some(Action::Scroll(ScrollDir::Click)));
        assert_eq!(Action::parse("joystick:upleft"), Some(Action::Joystick(JoyDir::UpLeft)));
        assert_eq!(Action::parse("profile:Gaming"), Some(Action::Profile("Gaming".into())));
        assert_eq!(Action::parse("dpi:next"), Some(Action::Dpi(DpiOp::Next)));
        assert_eq!(Action::parse("dpi:3"), Some(Action::Dpi(DpiOp::Set(3))));
        assert_eq!(Action::parse("antilock:toggle"), Some(Action::ToggleAntiLock));
        assert_eq!(Action::parse("command:flameshot gui"), Some(Action::Command("flameshot gui".into())));
        assert_eq!(Action::parse("nonsense verb:x"), None);
        assert_eq!(Action::parse(""), Some(Action::None));
    }

    #[test]
    fn serialize_roundtrip() {
        for text in [
            "key:b",
            "combo:leftctrl+w",
            "text:Hello world",
            "scroll:down",
            "joystick:right",
            "profile:Work",
            "dpi:next",
            "dpi:2",
            "antilock:toggle",
            "program:/usr/bin/firefox",
            "file:/home/user/doc.pdf",
            "script:/home/user/run.sh",
            "command:echo hi",
            "custom:leftshift+leftctrl+s",
            "none",
        ] {
            let action = Action::parse(text).unwrap_or_else(|| panic!("unparsable: {}", text));
            assert_eq!(Action::parse(&action.serialize()), Some(action), "roundtrip {}", text);
        }
    }

    #[test]
    fn joystick_axes() {
        assert_eq!(JoyDir::parse("up-left").unwrap().axes(), (-1, -1));
        assert_eq!(JoyDir::parse("DOWNRIGHT").unwrap().axes(), (1, 1));
        assert_eq!(JoyDir::parse("left").unwrap().axes(), (-1, 0));
    }
}
