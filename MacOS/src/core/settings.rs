// Made with Open Code (AI) for the world
//! Global settings of Key Remapper Ultra (independent of profiles).

/// What happens to the mappings when the program stops.
/// `Restore` (the default) gives every key its standard function
/// back; `Keep` leaves the last mapping in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitBehaviour {
    Restore,
    Keep,
}

impl Default for ExitBehaviour {
    fn default() -> Self {
        ExitBehaviour::Restore
    }
}

impl ExitBehaviour {
    pub fn parse(text: &str) -> Option<ExitBehaviour> {
        match text.trim().to_ascii_lowercase().as_str() {
            "restore" | "on" | "true" | "yes" | "1" | "" => Some(ExitBehaviour::Restore),
            "keep" | "off" | "false" | "no" | "0" => Some(ExitBehaviour::Keep),
            _ => None,
        }
    }
    pub fn serialize(self) -> String {
        match self {
            ExitBehaviour::Restore => "restore".into(),
            ExitBehaviour::Keep => "keep".into(),
        }
    }
}

/// The global settings file (settings.txt in the config directory).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub exit_behaviour: ExitBehaviour,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { exit_behaviour: ExitBehaviour::Restore }
    }
}

impl Settings {
    pub fn parse(text: &str) -> Result<Settings, String> {
        let mut settings = Settings::default();
        for (index, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let (left, right) = line
                .split_once('=')
                .ok_or_else(|| format!("line {}: expected 'name = value'", index + 1))?;
            match left.trim().to_ascii_lowercase().as_str() {
                "exit" | "exit-behaviour" | "exit-behavior" | "on-exit" => {
                    settings.exit_behaviour = ExitBehaviour::parse(right)
                        .ok_or_else(|| format!("line {}: exit must be restore or keep", index + 1))?;
                }
                other => return Err(format!("line {}: unknown setting '{}'", index + 1, other)),
            }
        }
        Ok(settings)
    }

    pub fn serialize(&self) -> String {
        format!(
            "# Key Remapper Ultra settings v1\n# exit: restore = every key gets its standard function back when the program stops.\nexit = {}\n",
            self.exit_behaviour.serialize()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let text = "# comment\nexit = keep\n";
        let settings = Settings::parse(text).unwrap();
        assert_eq!(settings.exit_behaviour, ExitBehaviour::Keep);
        assert_eq!(Settings::parse(&settings.serialize()).unwrap(), settings);
        let default = Settings::parse("").unwrap();
        assert_eq!(default.exit_behaviour, ExitBehaviour::Restore);
    }

    #[test]
    fn rejects_garbage() {
        assert!(Settings::parse("exit = maybe\n").is_err());
        assert!(Settings::parse("bogus = 1\n").is_err());
    }
}
