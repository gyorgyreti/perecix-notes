//! The phone app. The state of the notes belongs to the process, not to the window: the widget and the scheduled sync
//! use it too when the app is not open (`native`).

mod commands;
#[cfg(target_os = "android")]
mod native;
pub mod platform;
mod release;
pub mod state;
mod updater;

use notes_core::Patch;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

use crate::google;
use platform::Host;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notes_mobile::init())
        .setup(|app| {
            let h = app.handle();
            let st = state::open(&h.path().data_dir()?);
            st.attach(h.clone());
            let empty = {
                let s = st.store.lock();
                s.notes().is_empty() && s.account().is_empty()
            };
            let first = empty && !st.settings.lock().started;
            if first {
                st.store.lock().create(&Patch { text: Some(st.tr("welcome_phone")), ..Patch::default() });
            }
            google::spawn(Host);
            updater::spawn(h.clone());
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html#phone".into())).build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_info,
            commands::list_notes,
            commands::create_note,
            commands::update_note,
            commands::delete_note,
            commands::finish_note,
            commands::open_link,
            commands::list_trash,
            commands::restore_note,
            commands::purge_notes,
            commands::pin_note,
            commands::set_settings,
            commands::sync_status,
            commands::sync_login,
            commands::sync_logout,
            commands::sync_now,
            commands::update_check,
            commands::update_pending,
            commands::update_install,
        ])
        .run(tauri::generate_context!())
        .expect("Perecix Notes did not start");
}
