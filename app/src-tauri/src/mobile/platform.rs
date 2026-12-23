//! Amit a közös szinkron (`google`) a telefontól kér. Az asztali párja: `platform.rs`.

use serde::Serialize;

use super::state::{self, AppState};

/// Az állapot az egész folyamaté, ezért a `Host` csak egy üres fogantyú: ablak nélkül is használható.
#[derive(Clone, Copy)]
pub struct Host;

pub trait HostExt {
    fn st(&self) -> &'static AppState;
    fn send(&self, event: &str, payload: impl Serialize + Clone);
    fn open_url(&self, url: &str) -> Result<(), ()>;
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
    fn device_name(&self) -> String {
        "telefon".into()
    }
    fn active(&self) -> bool {
        self.st().foreground()
    }
}

/// A bejelentkezés az app saját, más appnak olvashatatlan mappájában van (az Android-mentésből kihagyva, lásd
/// a bővítmény `res/xml` szabályait). A felület ugyanaz, mint az asztali `keyring` csomagé.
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
