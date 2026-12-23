//! Globális gyorsbillentyűk.

use std::str::FromStr;
use std::sync::atomic::Ordering;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::settings::HOTKEYS;
use crate::state::{self, AppState};
use crate::windows;

fn parse(combo: &str) -> Option<Shortcut> {
    let parts: Vec<&str> = combo.split('+').map(|p| if p == "win" || p == "cmd" { "super" } else { p }).collect();
    Shortcut::from_str(&parts.join("+")).ok()
}

/// A beállított kombinációk lefoglalása; ami egy másik programé, az a `hotkeys_taken` listába kerül.
pub fn register(app: &AppHandle) {
    let st = app.state::<AppState>();
    let s = st.settings.lock().clone();
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let mut taken = Vec::new();
    for (action, _) in HOTKEYS {
        let combo = s.hotkey(action);
        if combo.is_empty() {
            continue;
        }
        let ok = parse(combo).is_some_and(|sc| {
            gs.on_shortcut(sc, move |app, _, ev| {
                if ev.state == ShortcutState::Pressed {
                    run(app, action);
                }
            })
            .is_ok()
        });
        if !ok {
            taken.push(action.to_string());
        }
    }
    *st.hotkeys_taken.lock() = taken;
}

fn run(app: &AppHandle, action: &str) {
    let st = app.state::<AppState>();
    match action {
        "new" => windows::new_at_cursor(app),
        "toggle" => state::set_hidden_all(app, !st.hidden_all.load(Ordering::SeqCst)),
        _ => {
            let on = !st.settings.lock().clickthrough;
            state::set_clickthrough(app, on);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_is_valid() {
        for (_, choices) in HOTKEYS {
            for c in choices.iter().filter(|c| !c.is_empty()) {
                assert!(parse(c).is_some(), "{c}");
            }
        }
    }
}
