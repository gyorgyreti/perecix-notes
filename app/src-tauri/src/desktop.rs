//! The start of the desktop app: note windows, tray icon, hotkeys, update.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use notes_core::{Patch, Store};
use parking_lot::Mutex;
use perecix_desktop::{autostart, updater};
use tauri::Manager;

use crate::settings::Settings;
use crate::state::AppState;
use crate::{commands, google, hotkeys, legacy, menus, tab, windows};

/// The app's name among the programs that start with the system: the one the uninstaller deletes (productName).
pub const NAME: &str = "Perecix Notes";

/// A copy being tried beside the user's own running one: it has its own folder, and keeps to itself.
pub fn test_folder() -> Option<PathBuf> {
    std::env::var_os("PERECIX_NOTES_DATA").map(PathBuf::from)
}

pub fn run() {
    let mut context = tauri::generate_context!();
    if test_folder().is_some() {
        context.config_mut().identifier += ".test";
    }
    let builder = tauri::Builder::default();
    #[cfg(not(windows))]
    let builder = builder.plugin(autostart::plugin(NAME));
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

            let own = test_folder();
            let data_dir = own.clone().or_else(|| app.path().data_dir().ok().map(|d| d.join("Perecix Notes"))).unwrap_or_else(|| PathBuf::from("."));
            std::fs::create_dir_all(&data_dir)?;
            let settings_path = data_dir.join("settings.json");
            let mut settings = Settings::load(&settings_path);
            let before = settings.clone();
            if own.is_none() {
                legacy::migrate(&h, &data_dir, &mut settings);
            }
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
            tab::start(&h)?;
            #[cfg(feature = "drive")]
            crate::drive::start(&h);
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
            commands::finish_note,
            commands::note_bar,
            commands::open_link,
            commands::list_trash,
            commands::restore_note,
            commands::purge_notes,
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
            tab::tab_look,
            tab::tab_drag_start,
            tab::tab_drag_end,
            tab::tab_toggle,
            tab::tab_close,
            tab::tab_height,
            tab::tab_do,
        ])
        .build(context)
        .expect("Perecix Notes did not start")
        .run(|_app, ev| match ev {
            // Closing the windows does not quit: the app goes on running in the tray.
            tauri::RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
            // A click on the Dock icon.
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { .. } => windows::open_main(_app, ""),
            _ => {}
        });
}
