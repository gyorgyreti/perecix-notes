//! Settings of each computer (`settings.json`).

use std::path::Path;

use notes_core::store::write_atomic;
use serde::{Deserialize, Serialize};

/// The hotkeys to choose from, the first is the default, the empty one is off. Ctrl+Alt is not among them: on a
/// Hungarian keyboard AltGr is the same, and it types punctuation. On a Mac the Cmd+Shift combinations are used
/// by other programs.
#[cfg(target_os = "macos")]
pub const HOTKEYS: [(&str, [&str; 4]); 3] = [
    ("new", ["ctrl+cmd+n", "ctrl+alt+cmd+n", "ctrl+shift+f9", ""]),
    ("toggle", ["ctrl+cmd+h", "ctrl+alt+cmd+h", "ctrl+shift+f10", ""]),
    ("clickthrough", ["ctrl+cmd+k", "ctrl+alt+cmd+k", "ctrl+shift+f11", ""]),
];
#[cfg(not(target_os = "macos"))]
pub const HOTKEYS: [(&str, [&str; 4]); 3] = [
    ("new", ["win+shift+n", "win+alt+n", "ctrl+shift+f9", ""]),
    ("toggle", ["win+shift+h", "win+alt+h", "ctrl+shift+f10", ""]),
    ("clickthrough", ["win+shift+k", "win+alt+k", "ctrl+shift+f11", ""]),
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// system | hu | en
    pub language: String,
    /// system | light | dark
    pub theme: String,
    pub tooltips: bool,
    pub clickthrough: bool,
    pub hotkey_new: String,
    pub hotkey_toggle: String,
    pub hotkey_clickthrough: String,
    /// The tab at the edge of the screen.
    #[cfg(desktop)]
    pub tab: perecix_tabs::window::Spot,
    /// The Google account whose notes are shown (empty = local notes).
    pub account: String,
    /// The old Post-it program's data has been taken over.
    pub legacy_done: bool,
    /// On phones: handwriting font on the notes.
    pub handwriting: bool,
    /// On phones: the first start's screen has been passed.
    pub started: bool,
    /// On phones: the notes kept in front as notifications.
    pub pinned: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "system".into(),
            theme: "system".into(),
            tooltips: true,
            clickthrough: false,
            hotkey_new: HOTKEYS[0].1[0].into(),
            hotkey_toggle: HOTKEYS[1].1[0].into(),
            hotkey_clickthrough: HOTKEYS[2].1[0].into(),
            #[cfg(desktop)]
            tab: Default::default(),
            account: String::new(),
            legacy_done: false,
            handwriting: true,
            started: false,
            pinned: Vec::new(),
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        std::fs::read(path).ok().and_then(|b| serde_json::from_slice::<Self>(&b).ok()).unwrap_or_default().sanitized()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        write_atomic(path, &serde_json::to_vec_pretty(self)?)
    }

    /// Changes one or more settings from the interface; unknown values are replaced by the default.
    pub fn patched(&self, patch: &serde_json::Value) -> Result<Self, String> {
        let mut v = serde_json::to_value(self).map_err(|e| e.to_string())?;
        for (k, new) in patch.as_object().into_iter().flatten() {
            // The account, the taking over and the pinning are not handled by the settings screen.
            if !["account", "legacy_done", "pinned"].contains(&k.as_str()) && v.get(k).is_some() {
                v[k] = new.clone();
            }
        }
        serde_json::from_value::<Self>(v).map(Self::sanitized).map_err(|e| e.to_string())
    }

    #[cfg_attr(mobile, allow(dead_code))]
    pub fn hotkey(&self, action: &str) -> &str {
        match action {
            "new" => &self.hotkey_new,
            "toggle" => &self.hotkey_toggle,
            _ => &self.hotkey_clickthrough,
        }
    }

    pub fn sanitized(mut self) -> Self {
        let pick = |v: &mut String, allowed: &[&str]| {
            if !allowed.contains(&v.as_str()) {
                *v = allowed[0].into();
            }
        };
        pick(&mut self.language, &["system", "hu", "en"]);
        pick(&mut self.theme, &["system", "light", "dark"]);
        pick(&mut self.hotkey_new, &HOTKEYS[0].1);
        pick(&mut self.hotkey_toggle, &HOTKEYS[1].1);
        pick(&mut self.hotkey_clickthrough, &HOTKEYS[2].1);
        #[cfg(desktop)]
        {
            self.tab = self.tab.sanitized();
        }
        self
    }

    #[cfg_attr(mobile, allow(dead_code))]
    /// The old program's `settings.json`: takes over the settings that exist there too.
    pub fn adopt_legacy(&mut self, v: &serde_json::Value) {
        let b = |k: &str, cur: bool| v.get(k).and_then(|x| x.as_bool()).unwrap_or(cur);
        self.tooltips = b("tooltips", self.tooltips);
        self.clickthrough = b("clickthrough", self.clickthrough);
        for (k, dst) in [("hotkey_new", &mut self.hotkey_new), ("hotkey_toggle", &mut self.hotkey_toggle), ("hotkey_clickthrough", &mut self.hotkey_clickthrough)] {
            if let Some(s) = v.get(k).and_then(|x| x.as_str()) {
                *dst = s.into();
            }
        }
        *self = self.clone().sanitized();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_and_allowed_settings_change() {
        let s = Settings::default().patched(&serde_json::json!({ "theme": "dark", "language": "xx", "account": "a@b.c", "pinned": ["1"], "nincs": 1 })).unwrap();
        assert_eq!((s.theme.as_str(), s.language.as_str(), s.account.as_str(), s.pinned.len()), ("dark", "system", "", 0));
    }

    #[test]
    fn legacy_settings_are_adopted() {
        let v = serde_json::from_slice(include_bytes!("../../../crates/notes-core/tests-data/post-it-13/settings.json")).unwrap();
        let mut s = Settings::default();
        s.adopt_legacy(&v);
        assert!(!s.tooltips && !s.clickthrough);
        #[cfg(not(target_os = "macos"))]
        assert_eq!(s.hotkey_new, "win+alt+n");
        s.adopt_legacy(&serde_json::json!({ "hotkey_new": "ctrl+q", "hotkey_toggle": "" }));
        assert_eq!((s.hotkey_new.as_str(), s.hotkey_toggle.as_str()), (HOTKEYS[0].1[0], ""));
    }
}
