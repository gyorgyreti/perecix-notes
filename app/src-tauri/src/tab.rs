//! The tab at the edge of the screen, with a panel: a new note, hiding or showing all, the click-through mode. The windows
//! are made by `perecix-tabs`, the same way in every Perecix app.

use std::sync::atomic::Ordering;

use perecix_tabs::window::{self, Host, Look, Part, Spot};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow};

use crate::state::{self, AppState};
use crate::{native, windows};

struct Tab;

impl Host for Tab {
    fn spot(&self, app: &AppHandle) -> Spot {
        app.state::<AppState>().settings.lock().tab.clone()
    }
    fn keep(&self, app: &AppHandle, spot: Spot) {
        set(app, spot);
    }
    fn page(&self, part: Part) -> WebviewUrl {
        let view = match part {
            Part::Tab => window::TAB,
            Part::Panel => window::PANEL,
        };
        WebviewUrl::App(format!("index.html#{view}").into())
    }
    fn title(&self, app: &AppHandle, part: Part) -> String {
        if part == Part::Tab { app.state::<AppState>().tr("tab_name") } else { "Perecix Notes".into() }
    }
    fn width(&self) -> f64 {
        310.0
    }
    fn made(&self, w: &WebviewWindow) {
        native::prepare(w);
        #[cfg(windows)]
        native::above_notes(w);
    }
}

pub fn start(app: &AppHandle) -> tauri::Result<()> {
    let Some(dir) = crate::desktop::test_folder().map(|d| d.join("tabs")).or_else(perecix_tabs::folder) else { return Ok(()) };
    window::start(app, dir, "notes", 1, Tab)
}

pub fn set(app: &AppHandle, spot: Spot) {
    let st = app.state::<AppState>();
    st.settings.lock().tab = spot;
    st.save_settings();
    window::apply(app);
    state::info_changed(app);
}

#[tauri::command]
pub fn tab_look(app: AppHandle) -> Look {
    window::look(&app)
}
#[tauri::command]
pub fn tab_drag_start(app: AppHandle) {
    window::drag_start(&app);
}
#[tauri::command]
pub fn tab_drag_end(app: AppHandle) {
    window::drag_end(&app);
}
#[tauri::command]
pub fn tab_toggle(app: AppHandle) {
    window::toggle(&app);
}
#[tauri::command]
pub fn tab_close(app: AppHandle) {
    window::hide_panel(&app);
}
#[tauri::command]
pub fn tab_height(app: AppHandle, h: f64) {
    window::panel_height(&app, h);
}

/// What can be chosen on the panel and in the tab's right-click menu.
#[tauri::command(async)]
pub fn tab_do(app: AppHandle, what: String) {
    let st = app.state::<AppState>();
    match what.as_str() {
        // The switch stays in sight: its new state is seen on it.
        "clickthrough" => {
            let on = !st.settings.lock().clickthrough;
            return state::set_clickthrough(&app, on);
        }
        "toggle" => return state::set_hidden_all(&app, !st.hidden_all.load(Ordering::SeqCst)),
        _ => {}
    }
    window::hide_panel(&app);
    match what.as_str() {
        // Not over the tab.
        "new" => windows::new_near_cursor(&app, perecix_tabs::DRAG_SHORT),
        "open" => windows::open_main(&app, ""),
        "settings" => windows::open_main(&app, "settings/general"),
        _ => {}
    }
}
