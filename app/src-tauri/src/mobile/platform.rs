//! What the shared sync (`google`) asks of the phone. Its desktop pair: `platform.rs`.

use serde::Serialize;

use super::state::{self, AppState};

/// The state belongs to the whole process, so `Host` is only an empty handle: it can be used without a window too.
#[derive(Clone, Copy)]
pub struct Host;

pub trait HostExt {
    fn st(&self) -> &'static AppState;
    fn send(&self, event: &str, payload: impl Serialize + Clone);
    fn open_url(&self, url: &str) -> Result<(), ()>;
    fn signing_in(&self, on: bool);
    fn return_scheme(&self) -> Option<&'static str>;
    fn device_name(&self) -> String;
    fn active(&self) -> bool;
}

impl HostExt for Host {
    fn st(&self) -> &'static AppState {
        state::get()
    }
    fn send(&self, event: &str, payload: impl Serialize + Clone) {
        use tauri::Emitter;
        if let Some(app) = self.st().app() {
            let _ = app.emit(event, payload);
        }
    }
    fn open_url(&self, url: &str) -> Result<(), ()> {
        use tauri_plugin_opener::OpenerExt;
        self.st().app().ok_or(())?.opener().open_url(url, None::<&str>).map_err(|_| ())
    }
    /// Android would freeze the app behind the browser: a short service keeps it awake during the sign-in.
    fn signing_in(&self, on: bool) {
        use tauri_plugin_notes_mobile::NotesMobileExt;
        if let Some(app) = self.st().app() {
            app.notes_mobile().signing_in(on, &self.st().tr("signing_in"));
        }
    }
    /// Its pair is `ReturnActivity` in the plugin's manifest.
    fn return_scheme(&self) -> Option<&'static str> {
        Some("perecix-notes")
    }
    fn device_name(&self) -> String {
        "phone".into()
    }
    fn active(&self) -> bool {
        self.st().foreground()
    }
}

/// The sign-in is in the app's own folder, which other apps can't read (left out of Android's backup, see the
/// plugin's `res/xml` rules). Its interface is the same as that of the `keyring` crate on desktops.
pub mod keyring {
    use std::io;
    use std::path::PathBuf;

    pub struct Entry(PathBuf);

    impl Entry {
        pub fn new(_service: &str, user: &str) -> io::Result<Self> {
            let dir = super::state::get().data_dir.join("secrets");
            std::fs::create_dir_all(&dir)?;
            Ok(Self(dir.join(user)))
        }
        pub fn get_password(&self) -> io::Result<String> {
            std::fs::read_to_string(&self.0)
        }
        pub fn set_password(&self, v: &str) -> io::Result<()> {
            notes_core::store::write_atomic(&self.0, v.as_bytes())
        }
        pub fn delete_credential(&self) -> io::Result<()> {
            std::fs::remove_file(&self.0)
        }
    }
}
