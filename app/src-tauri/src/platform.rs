//! What the shared sync (`google`) asks of the machine; on desktops the Tauri app and the system's keychain give it.
//! Its phone pair: `mobile/platform.rs`.

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::state::AppState;

pub use keyring;

pub type Host = AppHandle;

pub trait HostExt {
    fn st(&self) -> &AppState;
    fn send(&self, event: &str, payload: impl Serialize + Clone);
    fn open_url(&self, url: &str) -> Result<(), ()>;
    fn signing_in(&self, on: bool);
    /// The link that brings the app forward from the browser; on desktops the window is in sight anyway.
    fn return_scheme(&self) -> Option<&'static str>;
    fn device_name(&self) -> String;
    fn active(&self) -> bool;
}

impl HostExt for AppHandle {
    fn st(&self) -> &AppState {
        self.state::<AppState>().inner()
    }
    fn send(&self, event: &str, payload: impl Serialize + Clone) {
        let _ = self.emit(event, payload);
    }
    fn open_url(&self, url: &str) -> Result<(), ()> {
        self.opener().open_url(url, None::<&str>).map_err(|_| ())
    }
    fn signing_in(&self, _on: bool) {}
    fn return_scheme(&self) -> Option<&'static str> {
        None
    }
    fn device_name(&self) -> String {
        gethostname::gethostname().to_string_lossy().to_string()
    }
    fn active(&self) -> bool {
        true
    }
}
