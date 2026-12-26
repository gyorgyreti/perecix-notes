//! The app's shared state.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use notes_core::store::Change;
use notes_core::{Note, Patch, Store};
use parking_lot::Mutex;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::google::Sync;
use crate::i18n::{t, Lang};
use crate::settings::Settings;
use crate::windows::{Job, Windows};

pub struct AppState {
    pub data_dir: PathBuf,
    pub store: Mutex<Store>,
    pub settings: Mutex<Settings>,
    pub hidden_all: AtomicBool,
    pub sync: Sync,
    pub windows: Windows,
    /// Which hotkey can't be reserved, because another program uses it.
    pub hotkeys_taken: Mutex<Vec<String>>,
}

/// What the main window sees of the state.
#[derive(Clone, Serialize)]
pub struct Info {
    pub version: String,
    pub platform: &'static str,
    pub lang: &'static str,
    pub hidden_all: bool,
    pub save_error: Option<String>,
    pub hotkeys_taken: Vec<String>,
    pub settings: Settings,
}

impl AppState {
    pub fn settings_path(&self) -> PathBuf {
        self.data_dir.join("settings.json")
    }
    pub fn save_settings(&self) {
        let s = self.settings.lock().clone();
        if let Err(e) = s.save(&self.settings_path()) {
            self.store.lock().save_error = Some(e.to_string());
        }
    }
    pub fn lang(&self) -> Lang {
        Lang::resolve(&self.settings.lock().language)
    }
    pub fn tr(&self, key: &str) -> String {
        t(self.lang(), key).to_string()
    }
}

pub fn info(app: &AppHandle) -> Info {
    let st = app.state::<AppState>();
    let settings = st.settings.lock().clone();
    let save_error = st.store.lock().save_error.clone();
    let hotkeys_taken = st.hotkeys_taken.lock().clone();
    Info {
        version: app.package_info().version.to_string(),
        platform: std::env::consts::OS,
        lang: st.lang().code(),
        hidden_all: st.hidden_all.load(Ordering::SeqCst),
        save_error,
        hotkeys_taken,
        settings,
    }
}

/// The state or the settings have changed: refreshes the interfaces and the tray.
pub fn info_changed(app: &AppHandle) {
    let _ = app.emit("info", info(app));
    crate::menus::refresh_tray(app);
}

/// Notes have changed: refreshes their windows and the main window's list.
pub fn notes_changed(app: &AppHandle, ids: Vec<String>) {
    let st = app.state::<AppState>();
    for id in ids {
        st.windows.send(Job::Refresh(id));
    }
    let _ = app.emit_to("main", "notes", ());
}

pub fn update_note(app: &AppHandle, id: &str, patch: &Patch) {
    let st = app.state::<AppState>();
    let change = st.store.lock().update(id, patch);
    told(app, id, change);
}

/// The ✓: this note is done, or if its reminder repeats, this time of it.
pub fn finish_note(app: &AppHandle, id: &str) {
    let change = app.state::<AppState>().store.lock().finish(id);
    told(app, id, change);
}

fn told(app: &AppHandle, id: &str, change: Change) {
    let st = app.state::<AppState>();
    if change.synced {
        st.sync.local_changed();
    }
    if change.any {
        notes_changed(app, vec![id.into()]);
    }
}

pub fn create_note(app: &AppHandle, patch: &Patch) -> Note {
    let st = app.state::<AppState>();
    let n = st.store.lock().create(patch);
    st.sync.local_changed();
    notes_changed(app, vec![n.id.clone()]);
    n
}

pub fn delete_note(app: &AppHandle, id: &str) {
    let st = app.state::<AppState>();
    let gone = st.store.lock().delete(id);
    if gone {
        st.sync.local_changed();
        notes_changed(app, vec![id.into()]);
    }
}

pub fn restore_note(app: &AppHandle, id: &str) {
    let st = app.state::<AppState>();
    let back = st.store.lock().restore(id);
    if back {
        st.sync.local_changed();
        notes_changed(app, vec![id.into()]);
    }
}

pub fn purge_notes(app: &AppHandle, ids: &[String]) {
    let st = app.state::<AppState>();
    st.store.lock().purge(ids);
    st.sync.local_changed();
    notes_changed(app, Vec::new());
}

/// Whose reminder's time has come?
pub fn tick(app: &AppHandle) {
    let ids = app.state::<AppState>().store.lock().tick(notes_core::remind::local_now());
    if !ids.is_empty() {
        notes_changed(app, ids);
    }
}

pub fn set_hidden_all(app: &AppHandle, on: bool) {
    let st = app.state::<AppState>();
    if st.hidden_all.swap(on, Ordering::SeqCst) != on {
        st.windows.send(Job::RefreshAll);
        info_changed(app);
    }
}

pub fn set_clickthrough(app: &AppHandle, on: bool) {
    let st = app.state::<AppState>();
    st.settings.lock().clickthrough = on;
    st.save_settings();
    info_changed(app);
}

pub fn arrange(app: &AppHandle, mode: &str) {
    let st = app.state::<AppState>();
    let Some(screen) = st.windows.screens(app).first().copied() else { return };
    let moves = notes_core::arrange::arrange(mode, st.store.lock().notes(), screen.logical_work());
    for (id, patch) in moves {
        update_note(app, &id, &patch);
    }
}
