//! The tray icon with its menu, and the notes' right-click menu.

use std::sync::atomic::Ordering;

use notes_core::model::{LIST, PALETTE, RICH, TIME};
use notes_core::{Note, Patch};
use perecix_desktop::autostart;
use serde_json::json;
use tauri::image::Image;
use tauri::menu::{CheckMenuItemBuilder, Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::desktop::NAME;
use crate::state::{self, AppState};
use crate::windows;

const TRAY: &str = "main";
const COLOR_KEYS: [&str; 6] = ["yellow", "pink", "green", "blue", "orange", "purple"];

/// `win+shift+n` → `Win+Shift+N`
pub fn hotkey_label(combo: &str) -> String {
    let cap = |p: &str| p[..1].to_uppercase() + &p[1..];
    combo.split('+').filter(|p| !p.is_empty()).map(cap).collect::<Vec<_>>().join("+")
}

fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let st = app.state::<AppState>();
    let s = st.settings.lock().clone();
    let tr = |k: &str| st.tr(k);
    let with_key = |k: &str, combo: &str| if combo.is_empty() { tr(k) } else { format!("{}   ({})", tr(k), hotkey_label(combo)) };
    let mut arrange = SubmenuBuilder::new(app, tr("arrange"));
    for mode in notes_core::arrange::MODES {
        arrange = arrange.text(format!("arrange:{mode}"), tr(mode));
    }
    MenuBuilder::new(app)
        .text("open", tr("open"))
        .text("new", with_key("new", &s.hotkey_new))
        .separator()
        .item(&CheckMenuItemBuilder::with_id("hide_all", with_key("hide_all", &s.hotkey_toggle)).checked(st.hidden_all.load(Ordering::SeqCst)).build(app)?)
        .item(&CheckMenuItemBuilder::with_id("clickthrough", with_key("clickthrough", &s.hotkey_clickthrough)).checked(s.clickthrough).build(app)?)
        .item(&arrange.build()?)
        .separator()
        .item(&CheckMenuItemBuilder::with_id("tab", tr("tab")).checked(s.tab.visible).build(app)?)
        .item(&CheckMenuItemBuilder::with_id("autostart", tr("autostart")).checked(autostart::is_enabled(app, NAME)).build(app)?)
        .separator()
        .text("quit", tr("quit"))
        .build()
}

pub fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    TrayIconBuilder::with_id(TRAY)
        .menu(&tray_menu(app)?)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                windows::open_main(tray.app_handle(), "");
            }
        })
        .build(app)?;
    refresh_tray(app);
    Ok(())
}

/// The tray icon, its tooltip and menu by the current state and language.
pub fn refresh_tray(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(tray) = a.tray_by_id(TRAY) else { return };
        let st = a.state::<AppState>();
        let hidden = st.hidden_all.load(Ordering::SeqCst);
        let icon: Image = if hidden { tauri::include_image!("icons/tray-hidden.png") } else { tauri::include_image!("icons/32x32.png") };
        let _ = tray.set_icon(Some(icon));
        let mut extra = Vec::new();
        if hidden {
            extra.push(st.tr("tip_hidden"));
        }
        if st.settings.lock().clickthrough {
            extra.push(st.tr("tip_through"));
        }
        let tip = if extra.is_empty() { "Perecix Notes".into() } else { format!("Perecix Notes ({})", extra.join(", ")) };
        let _ = tray.set_tooltip(Some(tip));
        if let Ok(m) = tray_menu(&a) {
            let _ = tray.set_menu(Some(m));
        }
    });
}

/// The note's right-click menu. The items' identifier: `note:<note>:<field>:<value>`.
fn note_menu(app: &AppHandle, n: &Note) -> tauri::Result<Menu<Wry>> {
    let st = app.state::<AppState>();
    let tr = |k: &str| st.tr(k);
    let id = |field: &str, value: String| format!("note:{}:{field}:{value}", n.id);
    let check = |field: &str, value: String, label: String, on: bool| CheckMenuItemBuilder::with_id(id(field, value), label).checked(on).build(app);

    let mut color = SubmenuBuilder::new(app, tr("note_color"));
    for (key, hex) in COLOR_KEYS.iter().zip(PALETTE) {
        color = color.item(&check("color", hex.into(), tr(key), n.color == hex)?);
    }
    let mut rotation = SubmenuBuilder::new(app, tr("rotation"));
    for deg in [0, -3, 3, -6, 6, -15, 15] {
        let label = if deg == 0 { tr("straight") } else { format!("{deg:+}°") };
        rotation = rotation.item(&check("rotation", deg.to_string(), label, n.rotation == deg as f64)?);
    }
    let mut opacity = SubmenuBuilder::new(app, tr("opacity"));
    for pct in [100, 85, 70, 50] {
        opacity = opacity.item(&check("opacity", pct.to_string(), format!("{pct}%"), (n.opacity * 100.0).round() as i32 == pct)?);
    }
    let mut font = SubmenuBuilder::new(app, tr("font_size"));
    for size in [10, 12, 14, 18, 24] {
        font = font.item(&check("font_size", size.to_string(), size.to_string(), n.font_size == size)?);
    }
    let mut kind = SubmenuBuilder::new(app, tr("kind"));
    for (value, key) in [("", "kind_standard"), (LIST, "kind_list"), (TIME, "kind_time"), (RICH, "kind_rich")] {
        kind = kind.item(&check("kind", value.into(), tr(key), n.kind == value)?);
    }
    let text = |field: &str, label: String| MenuItemBuilder::with_id(id(field, String::new()), label).build(app);
    MenuBuilder::new(app)
        .item(&kind.build()?)
        .item(&text("remind", tr("remind"))?)
        .item(&check("folded", (!n.folded).to_string(), tr("folded"), n.folded)?)
        .separator()
        .items(&[&color.build()?, &rotation.build()?, &opacity.build()?, &font.build()?])
        .separator()
        .item(&check("topmost", (!n.topmost).to_string(), tr("topmost"), n.topmost)?)
        .item(&text("hide", tr("hide"))?)
        .text("open", tr("open"))
        .separator()
        .item(&text("delete", tr("delete"))?)
        .build()
}

pub fn popup_note_menu(app: &AppHandle, id: &str) {
    let (a, id) = (app.clone(), id.to_string());
    let _ = app.run_on_main_thread(move || {
        let note = a.state::<AppState>().store.lock().get(&id).cloned();
        if let (Some(n), Some(w)) = (note, windows::window(&a, &id)) {
            if let Ok(m) = note_menu(&a, &n) {
                let _ = w.popup_menu(&m);
            }
        }
    });
}

pub fn on_event(app: &AppHandle, event: &str) {
    let st = app.state::<AppState>();
    if let Some(rest) = event.strip_prefix("note:") {
        let mut p = rest.splitn(3, ':');
        let (Some(id), Some(field), Some(value)) = (p.next(), p.next(), p.next()) else { return };
        let number = || value.parse::<f64>().unwrap_or(0.0);
        let patch = match field {
            "color" => json!({ "color": value }),
            "rotation" => json!({ "rotation": number() }),
            "opacity" => json!({ "opacity": number() / 100.0 }),
            "font_size" => json!({ "font_size": number() }),
            "topmost" => json!({ "topmost": value == "true" }),
            "kind" => json!({ "kind": value }),
            "folded" => json!({ "folded": value == "true" }),
            "hide" => json!({ "visible": false }),
            "delete" | "remind" => {
                // The question appears on the note itself.
                let _ = app.emit_to(format!("note-{id}").as_str(), format!("ask-{field}").as_str(), ());
                return;
            }
            _ => return,
        };
        return state::update_note(app, id, &Patch::clean(&patch));
    }
    if let Some(mode) = event.strip_prefix("arrange:") {
        return state::arrange(app, mode);
    }
    match event {
        "open" => windows::open_main(app, ""),
        "new" => windows::new_at_cursor(app),
        "hide_all" => state::set_hidden_all(app, !st.hidden_all.load(Ordering::SeqCst)),
        "clickthrough" => {
            let on = !st.settings.lock().clickthrough;
            state::set_clickthrough(app, on);
        }
        "tab" => {
            let mut spot = st.settings.lock().tab.clone();
            spot.visible = !spot.visible;
            crate::tab::set(app, spot);
        }
        "autostart" => {
            let _ = autostart::set(app, NAME, !autostart::is_enabled(app, NAME));
            state::info_changed(app);
        }
        "quit" => app.exit(0),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn labels() {
        assert_eq!(super::hotkey_label("win+shift+n"), "Win+Shift+N");
        assert_eq!(super::hotkey_label("ctrl+shift+f10"), "Ctrl+Shift+F10");
        assert_eq!(super::hotkey_label(""), "");
    }
}
