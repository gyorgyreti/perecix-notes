//! Automatic update from the `latest.json` of the GitHub releases, with a signature check. It looks after the start and
//! every 6 hours; it installs only when the user asks for it.

use std::time::Duration;

use parking_lot::Mutex;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::state::AppState;

#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

#[derive(Clone, Serialize)]
pub struct UpdateInfo {
    pub version: String,
}

fn info(u: &Update) -> UpdateInfo {
    UpdateInfo { version: u.version.clone() }
}

pub async fn check(app: &AppHandle) -> Result<Option<UpdateInfo>, String> {
    let err = || app.state::<AppState>().tr("e_update_check");
    let found = match app.updater().map_err(|_| err())?.check().await {
        // The Mac's files may join a release later than the others: until then there is nothing new for a Mac.
        Err(tauri_plugin_updater::Error::TargetsNotFound(_)) => None,
        r => r.map_err(|_| err())?,
    };
    let out = found.as_ref().map(info);
    *app.state::<Pending>().0.lock() = found;
    let _ = app.emit("update", out.clone());
    Ok(out)
}

pub fn pending(app: &AppHandle) -> Option<UpdateInfo> {
    app.state::<Pending>().0.lock().as_ref().map(info)
}

pub async fn install(app: AppHandle) -> Result<(), String> {
    let tr = |k: &str| app.state::<AppState>().tr(k);
    if pending(&app).is_none() {
        check(&app).await?;
    }
    let update = app.state::<Pending>().0.lock().clone().ok_or_else(|| tr("e_update_none"))?;
    let (a, mut got) = (app.clone(), 0u64);
    update
        .download_and_install(
            move |chunk, total| {
                got += chunk as u64;
                let _ = a.emit("update-progress", total.filter(|t| *t > 0).map(|t| got * 100 / t));
            },
            || {},
        )
        .await
        .map_err(|e| format!("{} ({e})", tr("e_update_install")))?;
    app.restart();
}

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(20)).await;
        loop {
            let _ = check(&app).await;
            tokio::time::sleep(Duration::from_secs(6 * 3600)).await;
        }
    });
}
