//! Az asztali program indulása: cetliablakok, tálcaikon, gyorsbillentyűk, frissítés.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use notes_core::{Patch, Store};
use parking_lot::Mutex;
use tauri::Manager;

use crate::settings::Settings;
use crate::state::AppState;
use crate::{autostart, commands, google, hotkeys, legacy, menus, updater, windows};

#[cfg(not(windows))]
fn autostart_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    let b = tauri_plugin_autostart::Builder::new().app_name("Perecix Notes").arg(autostart::ARG);
    #[cfg(target_os = "macos")]
    let b = b.macos_launcher(tauri_plugin_autostart::MacosLauncher::LaunchAgent);
    b.build()
}

pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(not(windows))]
    let builder = builder.plugin(autostart_plugin());
    builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| windows::open_main(app, "")))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .on_menu_event(|app, ev| menus::on_event(app, ev.id().as_ref()))
        .setup(|app| {
            let h = app.handle().clone();
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let data_dir = app.path().data_dir().map(|d| d.join("Perecix Notes")).unwrap_or_else(|_| PathBuf::from("."));
            std::fs::create_dir_all(&data_dir)?;
            let settings_path = data_dir.join("settings.json");
            let mut settings = Settings::load(&settings_path);
            let before = settings.clone();
            legacy::migrate(&h, &data_dir, &mut settings);
            if settings != before {
                settings.save(&settings_path)?;
            }

            let (wins, jobs) = windows::Windows::new();
            app.manage(AppState {
                store: Mutex::new(Store::open(&data_dir)),
                settings: Mutex::new(settings),
                hidden_all: AtomicBool::new(false),
                sync: Default::default(),
                windows: wins,
                hotkeys_taken: Mutex::default(),
                data_dir,
            });
            app.manage(updater::Pending::default());
            google::init(&h);
            hotkeys::register(&h);
            menus::build_tray(&h)?;

            let st = h.state::<AppState>();
            let empty = {
                let s = st.store.lock();
                s.notes().is_empty() && s.account().is_empty()
            };
            if empty && !before.legacy_done {
                st.store.lock().create(&Patch { text: Some(st.tr("welcome")), ..Patch::default() });
            }
            windows::spawn(h.clone(), jobs);
            st.windows.send(windows::Job::RefreshAll);
            google::spawn(h.clone());
            updater::spawn(h.clone());
            if !std::env::args().any(|a| a == autostart::ARG) {
                windows::open_main(&h, "");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_info,
            commands::list_notes,
            commands::get_note,
            commands::note_ready,
            commands::update_note,
            commands::create_note,
            commands::delete_note,
            commands::new_near,
            commands::reset_position,
            commands::drag_note,
            commands::layout_note,
            commands::note_menu,
            commands::arrange,
            commands::set_hidden_all,
            commands::set_settings,
            commands::get_autostart,
            commands::set_autostart,
            commands::sync_status,
            commands::sync_login,
            commands::sync_logout,
            commands::sync_now,
            commands::update_check,
            commands::update_pending,
            commands::update_install,
            commands::quit,
        ])
        .build(tauri::generate_context!())
        .expect("a Perecix Notes nem indult el")
        .run(|_app, ev| match ev {
            // Az ablakok bezárása nem lép ki: a program a tálcán fut tovább.
            tauri::RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
            // Kattintás a Dock ikonjára.
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => windows::open_main(_app, ""),
            _ => {}
        });
}
