//! The commands the interface can call.

use notes_core::geometry::Bar;
use notes_core::store::Trashed;
use notes_core::{Note, Patch};
use perecix_desktop::{autostart, updater};
use serde_json::Value;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::desktop::NAME;
use crate::state::{self, AppState, Info};
use crate::windows::{self, Job};
use crate::{google, hotkeys, menus};

type S<'a> = State<'a, AppState>;

#[tauri::command]
pub fn get_info(app: AppHandle) -> Info {
    state::info(&app)
}

#[tauri::command]
pub fn list_notes(st: S) -> Vec<Note> {
    st.store.lock().notes().to_vec()
}

#[tauri::command]
pub fn get_note(st: S, id: String) -> Option<Note> {
    st.store.lock().get(&id).cloned()
}

/// The note's interface has loaded and drawn itself.
#[tauri::command]
pub fn note_ready(st: S, id: String) {
    st.windows.send(Job::Ready(id));
}

#[tauri::command(async)]
pub fn update_note(app: AppHandle, id: String, patch: Value) {
    state::update_note(&app, &id, &Patch::clean(&patch));
}

#[tauri::command(async)]
pub fn create_note(app: AppHandle) -> Note {
    state::set_hidden_all(&app, false);
    state::create_note(&app, &Patch::default())
}

#[tauri::command(async)]
pub fn delete_note(app: AppHandle, id: String) {
    state::delete_note(&app, &id);
}

#[tauri::command(async)]
pub fn finish_note(app: AppHandle, id: String) {
    state::finish_note(&app, &id);
}

#[tauri::command]
pub fn list_trash(st: S) -> Vec<Trashed> {
    st.store.lock().trash()
}

#[tauri::command(async)]
pub fn restore_note(app: AppHandle, id: String) {
    state::restore_note(&app, &id);
}

/// Deletes notes of the trash for good.
#[tauri::command(async)]
pub fn purge_notes(app: AppHandle, ids: Vec<String>) {
    state::purge_notes(&app, &ids);
}

#[tauri::command(async)]
pub fn reset_position(app: AppHandle, id: String) {
    windows::reset_position(&app, &id);
}

#[tauri::command(async)]
pub fn drag_note(app: AppHandle, id: String) {
    windows::start_drag(&app, &id);
}

#[tauri::command(async)]
pub fn layout_note(app: AppHandle, id: String, w: i32, h: i32, rotation: f64, commit: bool) {
    windows::layout(&app, &id, w, h, rotation, commit);
}

#[tauri::command(async)]
pub fn note_bar(app: AppHandle, id: String, size: Option<(f64, f64)>, open: f64) -> Option<Bar> {
    windows::set_bar(&app, &id, size, open)
}

/// A link in a note, in the system's own browser or mail program.
#[tauri::command(async)]
pub fn open_link(app: AppHandle, url: String) {
    if notes_core::model::is_link(&url) {
        let _ = app.opener().open_url(url, None::<&str>);
    }
}

#[tauri::command]
pub fn note_menu(app: AppHandle, id: String) {
    menus::popup_note_menu(&app, &id);
}

#[tauri::command(async)]
pub fn arrange(app: AppHandle, mode: String) {
    state::arrange(&app, &mode);
}

#[tauri::command(async)]
pub fn set_hidden_all(app: AppHandle, on: bool) {
    state::set_hidden_all(&app, on);
}

#[tauri::command(async)]
pub fn set_settings(app: AppHandle, patch: Value) -> Result<(), String> {
    let st = app.state::<AppState>();
    let new = st.settings.lock().patched(&patch)?;
    *st.settings.lock() = new;
    st.save_settings();
    if patch.as_object().is_some_and(|o| o.keys().any(|k| k.starts_with("hotkey_"))) {
        hotkeys::register(&app);
    }
    if patch.get("tab").is_some() || patch.get("language").is_some() {
        perecix_tabs::window::apply(&app);
    }
    state::info_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> bool {
    autostart::is_enabled(&app, NAME)
}

#[tauri::command(async)]
pub fn set_autostart(app: AppHandle, on: bool) -> Result<(), String> {
    let r = autostart::set(&app, NAME, on);
    state::info_changed(&app);
    r.map_err(|_| app.state::<AppState>().tr("e_autostart"))
}

#[tauri::command]
pub fn sync_status(st: S) -> google::Status {
    st.sync.status()
}

#[tauri::command]
pub async fn sync_login(app: AppHandle) -> Result<(), String> {
    google::login(&app).await?;
    windows::open_main(&app, "settings/sync");
    Ok(())
}

#[tauri::command]
pub async fn sync_logout(app: AppHandle) {
    google::logout(&app).await;
}

#[tauri::command]
pub fn sync_now(st: S) {
    st.sync.local_changed();
}

fn update_text(app: &AppHandle, e: updater::Error) -> String {
    let st = app.state::<AppState>();
    match e {
        updater::Error::Check => st.tr("e_update_check"),
        updater::Error::Nothing => st.tr("e_update_none"),
        updater::Error::Install(why) => format!("{} ({why})", st.tr("e_update_install")),
    }
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<updater::UpdateInfo>, String> {
    updater::check(&app).await.map_err(|e| update_text(&app, e))
}

#[tauri::command]
pub fn update_pending(app: AppHandle) -> Option<updater::UpdateInfo> {
    updater::pending(&app)
}

#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), String> {
    updater::install(app.clone()).await.map_err(|e| update_text(&app, e))
}

#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}
