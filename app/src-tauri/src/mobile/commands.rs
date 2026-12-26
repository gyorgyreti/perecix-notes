//! The commands the phone interface can call.

use notes_core::store::Trashed;
use notes_core::{Note, Patch};
use serde_json::Value;
use tauri::AppHandle;

use super::platform::{Host, HostExt};
use super::{state, updater};
use crate::google;

#[tauri::command]
pub fn get_info() -> state::Info {
    state::info()
}

#[tauri::command]
pub fn list_notes() -> Vec<Note> {
    state::get().store.lock().notes().to_vec()
}

#[tauri::command(async)]
pub fn create_note(patch: Value) -> Note {
    state::create_note(&Patch::clean(&patch))
}

#[tauri::command(async)]
pub fn update_note(id: String, patch: Value) {
    state::update_note(&id, &Patch::clean(&patch));
}

#[tauri::command(async)]
pub fn delete_note(id: String) {
    state::delete_note(&id);
}

#[tauri::command(async)]
pub fn finish_note(id: String) {
    state::finish_note(&id);
}

#[tauri::command]
pub fn list_trash() -> Vec<Trashed> {
    state::get().store.lock().trash()
}

#[tauri::command(async)]
pub fn restore_note(id: String) {
    state::restore_note(&id);
}

/// Deletes notes of the trash for good.
#[tauri::command(async)]
pub fn purge_notes(ids: Vec<String>) {
    state::purge_notes(&ids);
}

/// A link in a note, in the phone's browser or mail app.
#[tauri::command(async)]
pub fn open_link(url: String) {
    if notes_core::model::is_link(&url) {
        let _ = Host.open_url(&url);
    }
}

/// "Keep in front": the interface has already asked for the permission.
#[tauri::command(async)]
pub fn pin_note(id: String, on: bool) {
    state::pin(&id, on);
}

#[tauri::command(async)]
pub fn set_settings(patch: Value) -> Result<(), String> {
    let st = state::get();
    let new = st.settings.lock().patched(&patch)?;
    *st.settings.lock() = new;
    st.save_settings();
    state::info_changed(&Host);
    Ok(())
}

#[tauri::command]
pub fn sync_status() -> google::Status {
    state::get().sync.status()
}

#[tauri::command]
pub async fn sync_login() -> Result<(), String> {
    google::login(&Host).await
}

#[tauri::command]
pub async fn sync_logout() {
    google::logout(&Host).await;
}

#[tauri::command]
pub fn sync_now() {
    state::get().sync.local_changed();
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<updater::UpdateInfo>, String> {
    updater::check(&app).await
}

#[tauri::command]
pub fn update_pending() -> Option<updater::UpdateInfo> {
    updater::pending()
}

#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), String> {
    updater::install(&app).await
}
