//! The phone app's state: one for each process, whether the app or a widget started it.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::Duration;

use notes_core::{Note, Patch, Store};
use parking_lot::Mutex;
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_notes_mobile::NotesMobileExt;
use tokio::sync::Notify;

use super::platform::{Host, HostExt};
use crate::google::{self, Sync};
use crate::i18n::{t, Lang};
use crate::settings::Settings;

pub struct AppState {
    pub data_dir: PathBuf,
    pub store: Mutex<Store>,
    pub settings: Mutex<Settings>,
    pub sync: Sync,
    app: OnceLock<AppHandle>,
    foreground: AtomicBool,
    /// The system's language as Android tells it.
    system_lang: Mutex<Option<String>>,
    /// Tells the widgets and the notifications that something has changed.
    surfaces: Notify,
}

static STATE: OnceLock<AppState> = OnceLock::new();
static READY: OnceLock<()> = OnceLock::new();

/// Opens the state (once), from the app's data folder.
pub fn open(root: &Path) -> &'static AppState {
    let st = STATE.get_or_init(|| {
        let data_dir = root.join("notes");
        let _ = std::fs::create_dir_all(&data_dir);
        AppState {
            store: Mutex::new(Store::open(&data_dir)),
            settings: Mutex::new(Settings::load(&data_dir.join("settings.json"))),
            sync: Sync::default(),
            app: OnceLock::new(),
            foreground: AtomicBool::new(false),
            system_lang: Mutex::default(),
            surfaces: Notify::new(),
            data_dir,
        }
    });
    READY.get_or_init(|| google::init(&Host));
    st
}

pub fn get() -> &'static AppState {
    STATE.get().expect("the state has not been opened yet")
}

/// What the interface sees of the state.
#[derive(Clone, Serialize)]
pub struct Info {
    pub version: String,
    pub platform: &'static str,
    pub lang: &'static str,
    pub save_error: Option<String>,
    pub settings: Settings,
}

/// What the widgets and the notifications draw.
#[derive(Serialize)]
pub struct Surfaces {
    pub lang: &'static str,
    pub theme: String,
    pub handwriting: bool,
    pub signed_in: bool,
    pub notes: Vec<Surface>,
    pub texts: serde_json::Map<String, serde_json::Value>,
}

#[derive(Serialize)]
pub struct Surface {
    pub id: String,
    pub text: String,
    pub color: String,
    pub font_size: i32,
    pub pinned: bool,
}

impl AppState {
    pub fn save_settings(&self) {
        let s = self.settings.lock().clone();
        if let Err(e) = s.save(&self.data_dir.join("settings.json")) {
            self.store.lock().save_error = Some(e.to_string());
        }
    }
    pub fn lang(&self) -> Lang {
        let set = self.settings.lock().language.clone();
        match self.system_lang.lock().as_deref() {
            Some(sys) if set == "system" => Lang::resolve(if sys == "hu" { "hu" } else { "en" }),
            _ => Lang::resolve(&set),
        }
    }
    pub fn tr(&self, key: &str) -> String {
        t(self.lang(), key).to_string()
    }
    pub fn app(&self) -> Option<&AppHandle> {
        self.app.get()
    }
    pub fn foreground(&self) -> bool {
        self.foreground.load(Ordering::SeqCst)
    }

    /// The app has started: from now on the window and the widgets get the changes too.
    pub fn attach(&'static self, app: AppHandle) {
        if self.app.set(app.clone()).is_err() {
            return;
        }
        self.foreground.store(true, Ordering::SeqCst);
        tauri::async_runtime::spawn(async move {
            loop {
                self.surfaces.notified().await;
                // Do not redraw the widgets at every keystroke while typing.
                tokio::time::sleep(Duration::from_millis(400)).await;
                let _ = app.notes_mobile().refresh().await;
            }
        });
    }

    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    pub fn set_system_lang(&self, lang: &str) {
        let changed = self.system_lang.lock().replace(lang.into()).as_deref() != Some(lang);
        if changed && self.app().is_some() {
            info_changed(&Host);
        }
    }

    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    pub fn set_foreground(&self, on: bool) {
        self.foreground.store(on, Ordering::SeqCst);
        if on {
            self.sync.kick();
        }
    }
}

pub fn info() -> Info {
    let st = get();
    Info {
        version: env!("CARGO_PKG_VERSION").into(),
        platform: std::env::consts::OS,
        lang: st.lang().code(),
        save_error: st.store.lock().save_error.clone(),
        settings: st.settings.lock().clone(),
    }
}

pub fn info_changed(host: &Host) {
    host.send("info", info());
    host.st().surfaces.notify_one();
}

pub fn notes_changed(host: &Host, _ids: Vec<String>) {
    prune_pinned();
    host.send("notes", ());
    host.st().surfaces.notify_one();
}

pub fn update_note(id: &str, patch: &Patch) {
    let st = get();
    let change = st.store.lock().update(id, patch);
    if change.synced {
        st.sync.local_changed();
    }
    if change.any {
        notes_changed(&Host, vec![id.into()]);
    }
}

pub fn create_note(patch: &Patch) -> Note {
    let st = get();
    let n = st.store.lock().create(patch);
    st.sync.local_changed();
    notes_changed(&Host, vec![n.id.clone()]);
    n
}

pub fn delete_note(id: &str) {
    let st = get();
    let gone = st.store.lock().delete(id);
    if gone {
        st.sync.local_changed();
        notes_changed(&Host, vec![id.into()]);
    }
}

pub fn pin(id: &str, on: bool) {
    let st = get();
    {
        let mut s = st.settings.lock();
        s.pinned.retain(|p| p != id);
        if on {
            s.pinned.push(id.into());
        }
    }
    st.save_settings();
    info_changed(&Host);
}

/// A done or deleted note does not stay in front.
fn prune_pinned() {
    let st = get();
    let open: Vec<String> = st.store.lock().notes().iter().filter(|n| !n.done).map(|n| n.id.clone()).collect();
    let changed = {
        let mut s = st.settings.lock();
        let before = s.pinned.len();
        s.pinned.retain(|p| open.contains(p));
        s.pinned.len() != before
    };
    if changed {
        st.save_settings();
        Host.send("info", info());
    }
}

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn surfaces() -> Surfaces {
    let st = get();
    let s = st.settings.lock().clone();
    let notes = st.store.lock().notes().iter().rev().filter(|n| !n.done).map(|n| Surface { id: n.id.clone(), text: n.text.clone(), color: n.color.clone(), font_size: n.font_size, pinned: s.pinned.contains(&n.id) }).collect();
    let texts = [
        ("done", st.tr("phone_done")),
        ("take_down", st.tr("phone_take_down")),
        ("kept", st.tr("phone_kept")),
        ("empty", st.tr("phone_empty")),
        ("pick", st.tr("phone_pick")),
        ("gone", st.tr("phone_gone")),
        ("untitled", st.tr("phone_untitled")),
        ("new", st.tr("new")),
    ];
    Surfaces {
        lang: st.lang().code(),
        theme: s.theme,
        handwriting: s.handwriting,
        signed_in: st.sync.status().signed_in,
        notes,
        texts: texts.into_iter().map(|(k, v)| (k.to_string(), v.into())).collect(),
    }
}

/// Syncing in the background (scheduled job or the widget's ✓ button). After an upload it looks back once more: if
/// another computer has overwritten the file meanwhile, our own change goes up again. The answer: whether to retry later.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn sync_in_background() -> bool {
    tauri::async_runtime::block_on(async {
        for round in 0..4 {
            if round > 0 {
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
            let r = google::run_once(&Host).await;
            google::finished(&Host, &r);
            match r {
                Ok(true) => continue,
                Ok(false) | Err(google::Error::Auth) => return false,
                Err(_) => {
                    get().sync.retry_later();
                    return true;
                }
            }
        }
        false
    })
}
