//! On Android an update means downloading and installing the new APK. The app learns from the GitHub release's description
//! whether there is a newer APK; "Update now" opens it in the browser, and Android asks about the install.

use std::time::Duration;

use parking_lot::Mutex;
use tauri::{AppHandle, Emitter};
use tauri_plugin_opener::OpenerExt;

use super::release::newer_apk;
pub use super::release::UpdateInfo;
use super::state;

const LATEST: &str = "https://api.github.com/repos/gyorgyreti/perecix-notes/releases/latest";

static PENDING: Mutex<Option<UpdateInfo>> = Mutex::new(None);

pub async fn check(app: &AppHandle) -> Result<Option<UpdateInfo>, String> {
    let err = |_| state::get().tr("e_update_check");
    let client = reqwest::Client::builder().user_agent("PerecixNotes/1").timeout(Duration::from_secs(20)).build().map_err(err)?;
    let release = client.get(LATEST).send().await.and_then(|r| r.error_for_status()).map_err(err)?.json().await.map_err(err)?;
    let found = newer_apk(&release, env!("CARGO_PKG_VERSION"));
    *PENDING.lock() = found.clone();
    let _ = app.emit("update", found.clone());
    Ok(found)
}

pub fn pending() -> Option<UpdateInfo> {
    PENDING.lock().clone()
}

pub async fn install(app: &AppHandle) -> Result<(), String> {
    let st = state::get();
    let found = match pending() {
        Some(i) => i,
        None => check(app).await?.ok_or_else(|| st.tr("e_update_none"))?,
    };
    app.opener().open_url(found.url, None::<&str>).map_err(|_| st.tr("e_browser"))
}

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(15)).await;
        loop {
            if state::get().foreground() {
                let _ = check(&app).await;
            }
            tokio::time::sleep(Duration::from_secs(6 * 3600)).await;
        }
    });
}
