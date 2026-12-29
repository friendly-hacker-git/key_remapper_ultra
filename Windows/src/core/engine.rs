// Made with Open Code (AI) for the world
//! The remapping engine: a pure state machine that turns source key
//! events of ONE device into output events.
//!
//! The engine knows no Linux details - the daemon feeds it events and
//! executes whatever comes out. That keeps every rule testable:
//!
//! * **press trigger** - a key (or combination) pressed and released
//!   before any hold threshold fires its action,
//! * **hold trigger** - a key (or combination) held for N milliseconds
//!   fires its action once when the threshold is reached,
//! * **combinations** - when the pressed keys complete a combination
//!   rule, the combination wins over the single key rules,
//! * **anti-lock** - when two keys drive the same virtual axis in
//!   opposite directions (like a=left, d=right), the LAST pressed key
//!   wins and the earlier one resumes when the newer is released
//!   (games then follow the newest input instead of cancelling out),
//! * **pointer speed ("DPI")** - relative events are scaled by the
//!   current step; `dpi:next` climbs the profile's ladder and wraps
//!   from the highest step back to the lowest,
//! * **profile switching** - `profile:<name>` swaps the whole rule set
//!   and reports it as a notification event.
//!
//! Keys without a rule pass through unchanged - the engine only
//! consumes what it remaps.

use std::collections::{HashMap, HashSet};

use crate::action::{Action, DpiOp, ScrollDir};
use crate::keys::{AxisCode, KeyCode, combo_label, key_name};
use crate::profile::{Behavior, ComboRule, Profile};

/// The pointer speed step that counts as "unscaled" (factor 1.0).
pub const DPI_BASE: u32 = 320;

/// Source key marker for actions that do not belong to one key
/// (combination triggers).
const COMBO_SOURCE: KeyCode = 0xFFFF;

/// What the daemon has to do. Everything here is ONE step of output;
/// the daemon decides how it reaches the system (uinput, subprocess,
/// notification, socket to the GUI).
#[derive(Debug, Clone, PartialEq)]
pub enum OutputEvent {
    /// A key press or release on the virtual device.
    Key(KeyCode, bool),
    /// A wheel step or wheel click.
    Wheel(ScrollDir),
    /// Text to type.
    Text(String),
    /// A virtual axis value (joystick emulation), unit range -1..1.
    Axis(AxisCode, i32),
    /// New scale factor for relative (mouse) movements.
    RelScale(f64),
    /// An external action to run (program, file, script, command).
    Run(Action),
    /// Load another profile for this device (name from the rule).
    SwitchProfile(String),
    /// A message for the desktop notification (3 s, silent).
    Notify(String),
}

/// The engine for one device.
#[derive(Debug, Clone)]
pub struct Engine {
    pub profile: Profile,
    /// Keys currently held, in press order (newest last).
    held: Vec<KeyCode>,
    press_time: HashMap<KeyCode, u64>,
    /// Keys whose hold threshold already fired.
    hold_fired: HashSet<KeyCode>,
    /// The currently completed combination (rule keys), if any.
    combo: Option<ActiveCombo>,
    /// Active axis contributions per axis, in press order: the LAST
    /// entry is the effective one (anti-lock precedence).
    axes: HashMap<AxisCode, Vec<(KeyCode, i32)>>,
    dpi_index: usize,
}

#[derive(Debug, Clone)]
struct ActiveCombo {
    keys: Vec<KeyCode>,
    started: u64,
    fired: bool,
    hold_ms: Option<u64>,
}

impl Engine {
    pub fn new(profile: Profile) -> Engine {
        Engine {
            profile,
            held: Vec::new(),
            press_time: HashMap::new(),
            hold_fired: HashSet::new(),
            combo: None,
            axes: HashMap::new(),
            dpi_index: 0,
        }
    }

    /// The name of the active profile.
    pub fn profile_name(&self) -> &str {
        &self.profile.name
    }

    /// The current pointer speed factor (step / DPI_BASE). The daemon
    /// multiplies every relative movement with it.
    pub fn dpi_factor(&self) -> f64 {
        let step = self.profile.dpi_steps.get(self.dpi_index).copied().unwrap_or(DPI_BASE);
        step as f64 / DPI_BASE as f64
    }

    /// The current pointer speed step (for the notification).
    pub fn dpi_step(&self) -> u32 {
        self.profile.dpi_steps.get(self.dpi_index).copied().unwrap_or(DPI_BASE)
    }

    /// Feeds one source key event. Returns the output events to apply.
    pub fn on_key(&mut self, code: KeyCode, pressed: bool, now_ms: u64) -> Vec<OutputEvent> {
        if pressed {
            self.on_press(code, now_ms)
        } else {
            self.on_release(code, now_ms)
        }
    }

    /// Time driven checks (hold thresholds). Call regularly (the
    /// daemon ticks a few times per second; the engine only reacts to
    /// thresholds, so an idle engine does nothing at all).
    pub fn on_tick(&mut self, now_ms: u64) -> Vec<OutputEvent> {
        let mut out = Vec::new();
        // Single key hold triggers - members of the currently active
        // combination are skipped (the combination consumes them).
        let combo_keys: Vec<KeyCode> = self
            .combo
            .as_ref()
            .map(|combo| combo.keys.clone())
            .unwrap_or_default();
        for code in self.held.clone() {
            if self.hold_fired.contains(&code) || combo_keys.contains(&code) {
                continue;
            }
            let Some(start) = self.press_time.get(&code).copied() else {
                continue;
            };
            if let Some(events) = self.check_hold(code, now_ms.saturating_sub(start)) {
                self.hold_fired.insert(code);
                out.extend(events);
            }
        }
        // Combination hold triggers.
        if let Some(combo) = self.combo.clone() {
            if !combo.fired {
                if let Some(hold_ms) = combo.hold_ms {
                    if now_ms.saturating_sub(combo.started) >= hold_ms {
                        let rule = self
                            .profile
                            .combo_rules
                            .iter()
                            .find(|r| r.keys == combo.keys && r.hold_ms == combo.hold_ms)
                            .cloned();
                        if let Some(rule) = rule {
                            let events = self.run_action(&rule.action);
                            if let Some(active) = self.combo.as_mut() {
                                active.fired = true;
                            }
                            out.extend(events);
                        }
                    }
                }
            }
        }
        out
    }

    /// Fires a hold trigger for a key. Returns None while the
    /// threshold has not been reached yet.
    fn check_hold(&mut self, code: KeyCode, held_ms: u64) -> Option<Vec<OutputEvent>> {
        let behaviors = self.profile.key_rules.get(&code).cloned()?;
        for behavior in &behaviors {
            if let Some(threshold) = behavior.hold_ms {
                if held_ms >= threshold {
                    return Some(self.action_events_hold(code, &behavior.action));
                }
            }
        }
        None
    }

    /// Swaps the profile (a `profile:` action, the GUI or the tray).
    /// Everything currently held is released cleanly first; the new
    /// profile reports itself as a notification.
    pub fn switch_profile(&mut self, profile: Profile) -> Vec<OutputEvent> {
        let mut out = self.release_everything();
        self.profile = profile;
        out.push(OutputEvent::Notify(format!(
            "Profile \"{}\" loaded (device \"{}\")",
            self.profile.name, self.profile.device.name
        )));
        out
    }

    /// Toggles "prevent mutual key lock" (a mapped action, the GUI or
    /// the tray).
    pub fn toggle_anti_lock(&mut self) -> Vec<OutputEvent> {
        self.profile.anti_lock = !self.profile.anti_lock;
        let state = if self.profile.anti_lock { "enabled" } else { "disabled" };
        vec![OutputEvent::Notify(format!(
            "Prevent mutual key lock: {} (device \"{}\")",
            state, self.profile.device.name
        ))]
    }

    /// Releases everything (profile switches, exit with "restore").
    pub fn release_everything(&mut self) -> Vec<OutputEvent> {
        let mut out = Vec::new();
        let held: Vec<KeyCode> = self.held.drain(..).collect();
        let axes: Vec<AxisCode> = self.axes.keys().copied().collect();
        for axis in axes {
            out.push(OutputEvent::Axis(axis, 0));
        }
        self.axes.clear();
        self.combo = None;
        self.press_time.clear();
        self.hold_fired.clear();
        for code in held {
            if let Some(behaviors) = self.profile.key_rules.get(&code).cloned() {
                // Continuous outputs (joystick holds) get released.
                for behavior in behaviors {
                    if matches!(behavior.action, Action::Joystick(_)) {
                        out.extend(self.action_events_release(code, &behavior.action));
                    }
                }
            } else {
                out.push(OutputEvent::Key(code, false));
            }
        }
        out
    }

    // ---------------------------------------------------------------- press
    fn on_press(&mut self, code: KeyCode, now_ms: u64) -> Vec<OutputEvent> {
        if self.held.contains(&code) {
            return Vec::new(); // auto-repeat of the physical device
        }
        self.held.push(code);
        self.press_time.insert(code, now_ms);

        // Combinations first: does the new key complete one?
        if let Some(rule) = self.matching_combo() {
            let keys = rule.keys.clone();
            let hold_ms = rule.hold_ms;
            self.combo = Some(ActiveCombo { keys, started: now_ms, fired: false, hold_ms });
            // Members of the active combination are consumed; a
            // press-triggered combination fires right away.
            if hold_ms.is_none() {
                return self.run_action(&rule.action);
            }
            return Vec::new();
        }

        let behaviors = self.profile.key_rules.get(&code).cloned();
        // Keys that participate in combination rules are consumed even
        // while no combination is complete (otherwise their passthrough
        // would leak a stray press into the system).
        if behaviors.is_some() || self.key_in_combos(code) {
            // A press-triggered joystick output engages right away and
            // stays active until the release (movement keys).
            if let Some(list) = behaviors.as_ref() {
                for behavior in list {
                    if behavior.hold_ms.is_none() {
                        if let Action::Joystick(_) = behavior.action {
                            let events = self.action_events_hold(code, &behavior.action);
                            self.hold_fired.insert(code); // engaged; no second fire on release
                            return events;
                        }
                    }
                }
            }
            return Vec::new();
        }
        // Everything else passes through unchanged.
        vec![OutputEvent::Key(code, true)]
    }

    // -------------------------------------------------------------- release
    fn on_release(&mut self, code: KeyCode, now_ms: u64) -> Vec<OutputEvent> {
        self.held.retain(|k| *k != code);
        let pressed_at = self.press_time.remove(&code);

        // Release of a combination member: the combination is broken;
        // its members stay consumed for this cycle (their single key
        // rules do not fire behind a combination).
        if let Some(combo) = self.combo.clone() {
            if combo.keys.contains(&code) {
                if let Some(active) = self.combo.as_ref() {
                    let still_complete = active.keys.iter().all(|k| self.held.contains(k));
                    if !still_complete {
                        self.combo = None;
                    }
                }
                self.hold_fired.remove(&code);
                return Vec::new();
            }
        }

        let engaged = self.hold_fired.remove(&code);
        let behaviors = match self.profile.key_rules.get(&code).cloned() {
            Some(list) => list,
            None => {
                // Pure combination members do not pass through either.
                if self.key_in_combos(code) {
                    return Vec::new();
                }
                return vec![OutputEvent::Key(code, false)];
            }
        };
        let _ = (now_ms, pressed_at);
        let mut out = Vec::new();
        for behavior in behaviors {
            match behavior.hold_ms {
                // Hold trigger: only its continuous outputs (joystick)
                // need a release half when they engaged.
                Some(_) => {
                    if engaged && matches!(behavior.action, Action::Joystick(_)) {
                        out.extend(self.action_events_release(code, &behavior.action));
                    }
                }
                // Press trigger: fires only when no hold action acted.
                None => match &behavior.action {
                    Action::Joystick(_) => {
                        // Movement key: engaged on press, released here.
                        if engaged {
                            out.extend(self.action_events_release(code, &behavior.action));
                        }
                    }
                    _ => {
                        if !engaged {
                            out.extend(self.action_events_momentary(&behavior.action));
                        }
                    }
                },
            }
        }
        out
    }

    // -------------------------------------------------------------- actions
    /// A press-triggered action: momentary outputs (key, combination,
    /// text, wheel, run) with their release halves where they belong.
    fn action_events_momentary(&mut self, action: &Action) -> Vec<OutputEvent> {
        match action {
            Action::None => Vec::new(),
            Action::Key(target) => vec![
                OutputEvent::Key(*target, true),
                OutputEvent::Key(*target, false),
            ],
            Action::Combo(keys) | Action::Custom(keys) => {
                let mut out = Vec::new();
                for key in keys {
                    out.push(OutputEvent::Key(*key, true));
                }
                for key in keys.iter().rev() {
                    out.push(OutputEvent::Key(*key, false));
                }
                out
            }
            Action::Text(text) => vec![OutputEvent::Text(text.clone())],
            Action::Scroll(dir) => vec![OutputEvent::Wheel(*dir)],
            Action::Profile(name) => vec![OutputEvent::SwitchProfile(name.clone())],
            Action::Dpi(_) => vec![self.dpi_event(action)],
            Action::ToggleAntiLock => self.toggle_anti_lock(),
            Action::Program(_) | Action::File(_) | Action::Script(_) | Action::Command(_) => {
                vec![OutputEvent::Run(action.clone())]
            }
            // A momentary joystick output is a short tap on the
            // virtual stick: engage, then release.
            Action::Joystick(_) => {
                let mut out = self.action_events_hold(COMBO_SOURCE, action);
                out.extend(self.action_events_release(COMBO_SOURCE, action));
                out
            }
        }
    }

    /// The engage side of a hold-triggered action (continuous outputs
    /// start here; momentary ones fire once).
    fn action_events_hold(&mut self, source: KeyCode, action: &Action) -> Vec<OutputEvent> {
        match action {
            Action::None => Vec::new(),
            Action::Key(target) => vec![OutputEvent::Key(*target, true)],
            Action::Combo(keys) | Action::Custom(keys) => {
                keys.iter().map(|key| OutputEvent::Key(*key, true)).collect()
            }
            Action::Text(text) => vec![OutputEvent::Text(text.clone())],
            Action::Scroll(dir) => vec![OutputEvent::Wheel(*dir)],
            Action::Profile(name) => vec![OutputEvent::SwitchProfile(name.clone())],
            Action::Dpi(_) => vec![self.dpi_event(action)],
            Action::ToggleAntiLock => self.toggle_anti_lock(),
            Action::Program(_) | Action::File(_) | Action::Script(_) | Action::Command(_) => {
                vec![OutputEvent::Run(action.clone())]
            }
            Action::Joystick(dir) => {
                let (x, y) = dir.axes();
                let mut out = self.axis_contribute(source, 0, x);
                out.extend(self.axis_contribute(source, 1, y));
                out
            }
        }
    }

    /// The release side of a hold-triggered action.
    fn action_events_release(&mut self, source: KeyCode, action: &Action) -> Vec<OutputEvent> {
        match action {
            Action::Key(target) => vec![OutputEvent::Key(*target, false)],
            Action::Combo(keys) | Action::Custom(keys) => {
                keys.iter().rev().map(|key| OutputEvent::Key(*key, false)).collect()
            }
            Action::Joystick(dir) => {
                let (x, y) = dir.axes();
                let mut out = self.axis_remove(source, 0, x);
                out.extend(self.axis_remove(source, 1, y));
                out
            }
            _ => Vec::new(),
        }
    }

    /// Runs a combination action (press or hold triggered).
    fn run_action(&mut self, action: &Action) -> Vec<OutputEvent> {
        self.action_events_momentary(action)
    }

    // ---------------------------------------------------------------- axes
    /// Adds an axis contribution; returns the events that make the
    /// effective value visible. Anti-lock: the newest key wins.
    /// Without anti-lock: simultaneous opposite directions cancel out
    /// (sum 0) - the known behaviour the feature prevents.
    fn axis_contribute(&mut self, source: KeyCode, axis: AxisCode, value: i32) -> Vec<OutputEvent> {
        let list = self.axes.entry(axis).or_default();
        list.retain(|(code, _)| *code != source);
        list.push((source, value));
        if self.profile.anti_lock {
            let effective = list.last().map(|(_, v)| *v).unwrap_or(0);
            vec![OutputEvent::Axis(axis, effective)]
        } else {
            let sum: i32 = list.iter().map(|(_, v)| v).sum();
            vec![OutputEvent::Axis(axis, sum.clamp(-1, 1))]
        }
    }

    /// Removes an axis contribution; the next remaining (or the
    /// default) value becomes effective.
    fn axis_remove(&mut self, source: KeyCode, axis: AxisCode, _value: i32) -> Vec<OutputEvent> {
        if let Some(list) = self.axes.get_mut(&axis) {
            list.retain(|(code, _)| *code != source);
        }
        let effective = self
            .axes
            .get(&axis)
            .and_then(|list| list.last().map(|(_, v)| *v))
            .unwrap_or(0);
        vec![OutputEvent::Axis(axis, effective)]
    }

    // ----------------------------------------------------------------- dpi
    fn dpi_event(&mut self, action: &Action) -> OutputEvent {
        let steps = self.profile.dpi_steps.len().max(1);
        if let Action::Dpi(op) = action {
            match op {
                DpiOp::Next => {
                    self.dpi_index = (self.dpi_index + 1) % steps;
                }
                DpiOp::Set(n) => {
                    self.dpi_index = (*n).min(steps.saturating_sub(1));
                }
            }
        }
        OutputEvent::RelScale(self.dpi_factor())
    }

    // --------------------------------------------------------------- combos
    /// The combination rule that the currently held keys complete,
    /// considering the NEWEST key as the completing one.
    fn matching_combo(&self) -> Option<ComboRule> {
        let newest = self.held.last().copied()?;
        for rule in &self.profile.combo_rules {
            if rule.keys.contains(&newest)
                && rule.keys.iter().all(|key| self.held.contains(key))
            {
                return Some(rule.clone());
            }
        }
        None
    }

    /// Whether a key participates in any combination rule (used by
    /// the daemon to decide grab behaviour and by the GUI display).
    pub fn key_in_combos(&self, code: KeyCode) -> bool {
        self.profile.combo_rules.iter().any(|rule| rule.keys.contains(&code))
    }

    /// A short human readable description of a rule set (for logs).
    pub fn describe(&self) -> String {
        format!(
            "{} key rules, {} combination rules, anti-lock {}",
            self.profile.key_rules.len(),
            self.profile.combo_rules.len(),
            if self.profile.anti_lock { "on" } else { "off" }
        )
    }
}

/// Parses a whole behavior list for the GUI (edit dialogs).
pub fn behaviors_of(profile: &Profile, code: KeyCode) -> &[Behavior] {
    profile.key_rules.get(&code).map(|list| list.as_slice()).unwrap_or(&[])
}

/// Label helper for the GUI: key name or alias.
pub fn rule_label(profile: &Profile, code: KeyCode) -> String {
    profile
        .aliases
        .get(&code)
        .cloned()
        .unwrap_or_else(|| key_name(code))
}

/// Label helper for combinations.
pub fn combo_rule_label(rule: &ComboRule) -> String {
    combo_label(&rule.keys)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::Profile;

    fn engine_from(text: &str) -> Engine {
        Engine::new(Profile::parse(text).expect("test profile"))
    }

    const SIMPLE: &str = "profile = P\ndevice = 1:2 | Test Dev\n\
        a = key:left\n\
        s = press:key:down ; hold:1000:profile:Media\n\
        d = joystick:right\n\
        f = dpi:next\n\
        g = scroll:up\n\
        h = text:hi\n\
        j = combo:leftctrl+w\n\
        k = command:echo hi\n";

    #[test]
    fn passthrough_without_rule() {
        let mut engine = engine_from(SIMPLE);
        // q has no rule: passes through.
        assert_eq!(engine.on_key(16, true, 0), vec![OutputEvent::Key(16, true)]);
        assert_eq!(engine.on_key(16, false, 10), vec![OutputEvent::Key(16, false)]);
    }

    #[test]
    fn plain_press_fires_on_release() {
        let mut engine = engine_from(SIMPLE);
        assert!(engine.on_key(30, true, 0).is_empty());
        let out = engine.on_key(30, false, 50);
        assert_eq!(out, vec![OutputEvent::Key(105, true), OutputEvent::Key(105, false)]);
    }

    #[test]
    fn hold_fires_at_threshold_and_not_on_release() {
        let mut engine = engine_from(SIMPLE);
        // s = press:down ; hold:1000:profile:Media
        assert!(engine.on_key(31, true, 0).is_empty());
        let out = engine.on_tick(500);
        assert!(out.is_empty()); // below the threshold
        let out = engine.on_tick(1000);
        assert_eq!(out, vec![OutputEvent::SwitchProfile("Media".into())]);
        // The release afterwards does not fire the press action.
        let out = engine.on_key(31, false, 1100);
        assert!(out.is_empty());
    }

    #[test]
    fn release_before_threshold_fires_press_action() {
        let mut engine = engine_from(SIMPLE);
        engine.on_key(31, true, 0);
        engine.on_tick(999);
        let out = engine.on_key(31, false, 999);
        assert_eq!(out, vec![OutputEvent::Key(108, true), OutputEvent::Key(108, false)]);
    }

    #[test]
    fn joystick_engages_on_press_and_releases_on_release() {
        let mut engine = engine_from(SIMPLE);
        // d = joystick:right: movement keys engage on the PRESS and
        // stay active as long as the key is held.
        let out = engine.on_key(32, true, 0);
        assert_eq!(out, vec![OutputEvent::Axis(0, 1), OutputEvent::Axis(1, 0)]);
        assert!(engine.on_tick(5000).is_empty()); // already engaged, no hold timer
        let out = engine.on_key(32, false, 100);
        assert_eq!(out, vec![OutputEvent::Axis(0, 0), OutputEvent::Axis(1, 0)]);
    }

    #[test]
    fn anti_lock_newest_key_wins() {
        let text = "profile = P\ndevice = 1:2 | Dev\nanti-lock = on\n\
            a = joystick:left\n\
            d = joystick:right\n";
        let mut engine = engine_from(text);
        let out = engine.on_key(30, true, 0); // a -> left
        assert_eq!(out, vec![OutputEvent::Axis(0, -1), OutputEvent::Axis(1, 0)]);
        let out = engine.on_key(32, true, 10); // d -> right (newest wins)
        assert_eq!(out, vec![OutputEvent::Axis(0, 1), OutputEvent::Axis(1, 0)]);
        // Releasing d: a is still held and resumes.
        let out = engine.on_key(32, false, 20);
        assert_eq!(out, vec![OutputEvent::Axis(0, -1), OutputEvent::Axis(1, 0)]);
    }

    #[test]
    fn without_anti_lock_directions_cancel() {
        let text = "profile = P\ndevice = 1:2 | Dev\n\
            a = joystick:left\n\
            d = joystick:right\n";
        let mut engine = engine_from(text);
        engine.on_key(30, true, 0);
        let out = engine.on_key(32, true, 10);
        // Sum of left + right = 0: the character stops (exactly the
        // behaviour the anti-lock feature prevents).
        assert_eq!(out, vec![OutputEvent::Axis(0, 0), OutputEvent::Axis(1, 0)]);
    }

    #[test]
    fn dpi_ladder_wraps() {
        let mut engine = engine_from(SIMPLE);
        // Default steps: 80,160,320,640,1280,2560,3000 up to 7000; base 320.
        assert!((engine.dpi_factor() - 0.25).abs() < 1e-9);
        engine.on_key(33, true, 0); // f = dpi:next
        let out = engine.on_key(33, false, 10);
        assert_eq!(out, vec![OutputEvent::RelScale(0.5)]);
        for _ in 0..3 {
            engine.on_key(33, true, 0);
            engine.on_key(33, false, 1);
        }
        assert_eq!(engine.dpi_step(), 1280);
        for _ in 0..10 {
            engine.on_key(33, true, 0);
            engine.on_key(33, false, 1);
        }
        assert_eq!(engine.dpi_step(), 7000); // last step of the ladder
        engine.on_key(33, true, 0); // wraps back to the lowest step
        engine.on_key(33, false, 1);
        assert_eq!(engine.dpi_step(), 80);
        assert!((engine.dpi_factor() - 0.25).abs() < 1e-9);
    }

    #[test]
    fn combo_press_fires_on_completion() {
        let text = "profile = P\ndevice = 1:2 | Dev\n\
            leftctrl+g = text:gg\n\
            g = key:x\n";
        let mut engine = engine_from(text);
        assert!(engine.on_key(29, true, 0).is_empty()); // leftctrl: no single rule
        let out = engine.on_key(34, true, 10); // completes leftctrl+g
        assert_eq!(out, vec![OutputEvent::Text("gg".into())]);
        // Members are consumed: releasing g does NOT fire its single rule.
        let out = engine.on_key(34, false, 20);
        assert!(out.is_empty());
        // After the combination broke, a plain g works again.
        engine.on_key(29, false, 21);
        engine.on_key(34, true, 30);
        let out = engine.on_key(34, false, 40);
        assert_eq!(out, vec![OutputEvent::Key(45, true), OutputEvent::Key(45, false)]);
    }

    #[test]
    fn combo_members_do_not_fire_their_own_hold() {
        let text = "profile = P\ndevice = 1:2 | Dev\n\
            leftctrl+g = text:gg\n\
            g = hold:500:profile:Ooops\n";
        let mut engine = engine_from(text);
        engine.on_key(29, true, 0);
        engine.on_key(34, true, 0);
        assert!(engine.on_tick(600).is_empty()); // the combination consumes g
        engine.on_key(34, false, 700);
        engine.on_key(29, false, 700);
    }

    #[test]
    fn combo_hold_fires_only_after_threshold() {
        let text = "profile = P\ndevice = 1:2 | Dev\n\
            leftshift+leftalt+f1 = hold:1500:command:echo hi\n";
        let mut engine = engine_from(text);
        engine.on_key(42, true, 0);
        engine.on_key(56, true, 0);
        engine.on_key(59, true, 0);
        assert!(engine.on_tick(1000).is_empty());
        let out = engine.on_tick(1500);
        assert_eq!(out, vec![OutputEvent::Run(Action::Command("echo hi".into()))]);
        // Breaking the combination after firing does nothing extra.
        let out = engine.on_key(59, false, 1600);
        assert!(out.is_empty());
    }

    #[test]
    fn combo_broken_before_threshold_does_nothing() {
        let text = "profile = P\ndevice = 1:2 | Dev\n\
            leftshift+leftalt+f1 = hold:1500:command:echo hi\n";
        let mut engine = engine_from(text);
        engine.on_key(42, true, 0);
        engine.on_key(56, true, 0);
        engine.on_key(59, true, 0);
        engine.on_tick(100);
        let out = engine.on_key(59, false, 200);
        assert!(out.is_empty());
        assert!(engine.on_tick(2000).is_empty());
    }

    #[test]
    fn profile_switch_releases_everything() {
        let mut engine = engine_from(SIMPLE);
        engine.on_key(32, true, 0); // d -> joystick axis engaged
        engine.on_tick(0);
        let mut other = Profile::parse("profile = Q\ndevice = 1:2 | Test Dev\nz = key:y\n").unwrap();
        other.anti_lock = true;
        let out = engine.switch_profile(other);
        // Axes neutralized + the notification.
        assert!(out.contains(&OutputEvent::Axis(0, 0)));
        assert!(out.contains(&OutputEvent::Axis(1, 0)));
        assert!(out
            .iter()
            .any(|e| matches!(e, OutputEvent::Notify(text) if text.contains("Q"))));
        assert!(engine.profile.anti_lock);
        assert_eq!(engine.describe(), "1 key rules, 0 combination rules, anti-lock on");
    }

    #[test]
    fn anti_lock_toggle_action() {
        let text = "profile = P\ndevice = 1:2 | Dev\nb = antilock:toggle\n";
        let mut engine = engine_from(text);
        assert!(!engine.profile.anti_lock);
        engine.on_key(48, true, 0);
        let out = engine.on_key(48, false, 10);
        assert!(matches!(out[0], OutputEvent::Notify(_)));
        assert!(engine.profile.anti_lock);
    }

    #[test]
    fn text_scroll_combo_and_run_actions() {
        let mut engine = engine_from(SIMPLE);
        engine.on_key(34, true, 0); // g = scroll:up
        assert_eq!(engine.on_key(34, false, 5), vec![OutputEvent::Wheel(ScrollDir::Up)]);
        engine.on_key(35, true, 0); // h = text:hi
        assert_eq!(engine.on_key(35, false, 5), vec![OutputEvent::Text("hi".into())]);
        engine.on_key(36, true, 0); // j = combo:leftctrl+w
        let out = engine.on_key(36, false, 5);
        assert_eq!(
            out,
            vec![
                OutputEvent::Key(29, true),
                OutputEvent::Key(17, true),
                OutputEvent::Key(17, false),
                OutputEvent::Key(29, false)
            ]
        );
        engine.on_key(37, true, 0); // k = command
        assert_eq!(
            engine.on_key(37, false, 5),
            vec![OutputEvent::Run(Action::Command("echo hi".into()))]
        );
    }

    #[test]
    fn combo_triggered_joystick_is_a_tap() {
        let text = "profile = P\ndevice = 1:2 | Dev\n\
            leftctrl+m = joystick:down\n";
        let mut engine = engine_from(text);
        engine.on_key(29, true, 0);
        let out = engine.on_key(50, true, 10); // completes the combination
        // A combination-triggered joystick output is a short tap on
        // the virtual stick: engage, then release.
        assert_eq!(
            out,
            vec![
                OutputEvent::Axis(0, 0),
                OutputEvent::Axis(1, 1),
                OutputEvent::Axis(0, 0),
                OutputEvent::Axis(1, 0)
            ]
        );
    }
}
