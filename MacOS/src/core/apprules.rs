// Made with Open Code (AI) for the world
//! Per-application rules: which profile is active while which program
//! runs, and what happens for programs without a rule.

/// What to do when the running program has no rule of its own.
/// `Keep` (the default) leaves the last profile active, `Hardware`
/// drops the mapping so the device uses its standard assignment, and
/// `Profile(name)` loads a fixed default profile (falls back to Keep
/// when that profile no longer exists).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefaultPolicy {
    Keep,
    Hardware,
    Profile(String),
}

impl Default for DefaultPolicy {
    fn default() -> Self {
        DefaultPolicy::Keep
    }
}

impl DefaultPolicy {
    pub fn parse(text: &str) -> Option<DefaultPolicy> {
        let text = text.trim();
        match text.to_ascii_lowercase().as_str() {
            "keep" | "last" | "" => Some(DefaultPolicy::Keep),
            "hardware" | "default" | "standard" | "none" => Some(DefaultPolicy::Hardware),
            _ => Some(DefaultPolicy::Profile(text.to_string())),
        }
    }

    pub fn serialize(&self) -> String {
        match self {
            DefaultPolicy::Keep => "keep".to_string(),
            DefaultPolicy::Hardware => "hardware".to_string(),
            DefaultPolicy::Profile(name) => name.clone(),
        }
    }
}

/// The per-app section of a profile: process names mapped to profile
/// names. Matching is by process name (case insensitive), so it works
/// the same on X11 and Wayland.
#[derive(Debug, Clone, Default)]
pub struct AppRules {
    pub rules: Vec<(String, String)>,
    pub default: DefaultPolicy,
}

impl AppRules {
    /// The profile for a running process name, if a rule matches.
    pub fn profile_for(&self, process: &str) -> Option<&str> {
        let process = process.trim().to_ascii_lowercase();
        self.rules
            .iter()
            .find(|(name, _)| *name == process)
            .map(|(_, profile)| profile.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policies() {
        assert_eq!(DefaultPolicy::parse("keep"), Some(DefaultPolicy::Keep));
        assert_eq!(DefaultPolicy::parse("hardware"), Some(DefaultPolicy::Hardware));
        assert_eq!(DefaultPolicy::parse("My Preset"), Some(DefaultPolicy::Profile("My Preset".into())));
        assert_eq!(DefaultPolicy::parse("keep").unwrap().serialize(), "keep");
    }

    #[test]
    fn matching() {
        let rules = AppRules {
            rules: vec![("firefox".into(), "Web".into()), ("steam".into(), "Gaming".into())],
            default: DefaultPolicy::Keep,
        };
        assert_eq!(rules.profile_for("Firefox"), Some("Web"));
        assert_eq!(rules.profile_for("STEAM"), Some("Gaming"));
        assert_eq!(rules.profile_for("gnome-terminal"), None);
    }
}
