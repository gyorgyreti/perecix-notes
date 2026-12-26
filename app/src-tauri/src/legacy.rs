//! Moving over from the old Post-it program: stopping the running copy, taking over the notes, the settings, the
//! sign-in and the automatic start. We do not change the old program's files.

use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use notes_core::legacy::{has_data, import, source_dir_from_command, Live};
use notes_core::Note;
use serde_json::Value;
use tauri::AppHandle;

use crate::settings::Settings;

/// The old program looked for a free port from 8765 on.
const PORTS: std::ops::Range<u16> = 8765..8785;

fn port_open(port: u16) -> bool {
    TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(300)).is_ok()
}

async fn get(http: &reqwest::Client, port: u16, path: &str) -> Option<Value> {
    http.get(format!("http://127.0.0.1:{port}/api/{path}")).send().await.ok()?.json().await.ok()
}

/// The notes of the running old copies; then we stop them, so that two programs do not run.
fn take_over_running() -> Vec<Live> {
    let probes: Vec<_> = PORTS.map(|p| (p, std::thread::spawn(move || port_open(p)))).collect();
    let open: Vec<u16> = probes.into_iter().filter_map(|(p, t)| t.join().unwrap_or(false).then_some(p)).collect();
    if open.is_empty() {
        return Vec::new();
    }
    tauri::async_runtime::block_on(async {
        let mut out = Vec::new();
        let Ok(http) = reqwest::Client::builder().no_proxy().timeout(Duration::from_secs(3)).build() else { return out };
        for port in open {
            // Only Post-it answers like this; we do not touch another program's server.
            if !get(&http, port, "version").await.is_some_and(|v| v.get("arrange_modes").is_some()) {
                continue;
            }
            let account = get(&http, port, "sync").await.and_then(|s| Some(s.get("email")?.as_str()?.to_lowercase())).unwrap_or_default();
            if let Some(notes) = get(&http, port, "notes").await.and_then(|v| Some(v.get("notes")?.as_array()?.iter().filter_map(Note::from_value).collect())) {
                out.push(Live { account, notes });
            }
            let _ = http.post(format!("http://127.0.0.1:{port}/api/shutdown")).json(&serde_json::json!({})).send().await;
            let until = Instant::now() + Duration::from_secs(8);
            while port_open(port) && Instant::now() < until {
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        }
        out
    })
}

#[cfg(windows)]
mod os {
    use super::*;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
    use winreg::RegKey;

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const NAME: &str = "PostIt";

    fn run_key() -> Option<RegKey> {
        RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN, KEY_READ | KEY_WRITE).ok()
    }
    pub fn autostart_command() -> Option<String> {
        run_key()?.get_value(NAME).ok()
    }
    pub fn remove_autostart() {
        if let Some(k) = run_key() {
            let _ = k.delete_value(NAME);
        }
    }
    pub fn installed_dir() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Post-it"))
    }

    /// The old program saved the sign-in with encryption bound to the Windows user (DPAPI).
    pub fn read_token(v: &Value) -> Option<String> {
        use base64::Engine;
        use windows_sys::Win32::Foundation::LocalFree;
        use windows_sys::Win32::Security::Cryptography::{CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};
        let mut data = base64::engine::general_purpose::STANDARD.decode(v.get("dpapi")?.as_str()?).ok()?;
        let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_mut_ptr() };
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        let plain = unsafe {
            if CryptUnprotectData(&input, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out) == 0 {
                return None;
            }
            let plain = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
            LocalFree(out.pbData as _);
            plain
        };
        String::from_utf8(plain).ok()
    }
}

#[cfg(target_os = "macos")]
mod os {
    use super::*;

    fn agent() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("HOME")?).join("Library/LaunchAgents/hu.postit.app.plist"))
    }
    pub fn autostart_command() -> Option<String> {
        // For the version run from source the file also holds the path of the .py.
        let text = std::fs::read_to_string(agent()?).ok()?;
        Some(text.replace("<string>", "\"").replace("</string>", "\""))
    }
    pub fn remove_autostart() {
        if let Some(a) = agent() {
            let _ = std::fs::remove_file(a);
        }
    }
    pub fn installed_dir() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support/Post-it"))
    }
    /// The old program wrote into the keychain with the system's `security` command, so that can read it back
    /// without asking for a password.
    pub fn read_token(v: &Value) -> Option<String> {
        v.get("keychain")?.as_bool().filter(|b| *b)?;
        let out = std::process::Command::new("/usr/bin/security").args(["find-generic-password", "-s", "Post-it", "-a", "google", "-w"]).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod os {
    use super::*;
    pub fn autostart_command() -> Option<String> {
        None
    }
    pub fn remove_autostart() {}
    pub fn installed_dir() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share/Post-it"))
    }
    pub fn read_token(v: &Value) -> Option<String> {
        Some(v.to_string())
    }
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// (account, permanent access) from the old program's sign-in.
fn token(dir: &Path) -> Option<(String, String)> {
    let raw = os::read_token(&read_json(&dir.join("google_token.json"))?)?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    let s = |k: &str| v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from);
    Some((s("email")?.to_lowercase(), s("refresh_token")?))
}

/// Runs at start, before the store is opened. At the first start it takes over everything; later it does something
/// only if the old program is still running (then it also takes over what was written there meanwhile).
pub fn migrate(app: &AppHandle, data_dir: &Path, settings: &mut Settings) {
    let first = !settings.legacy_done;
    let live = take_over_running();
    if !first && live.is_empty() {
        return;
    }
    let command = os::autostart_command();
    let mut dirs: Vec<PathBuf> = command.as_deref().and_then(source_dir_from_command).into_iter().chain(os::installed_dir()).filter(|d| has_data(d)).collect();
    // With several old folders the last used one is first.
    let used = |d: &PathBuf| std::fs::read_dir(d).ok().and_then(|f| f.flatten().filter_map(|f| f.metadata().ok()?.modified().ok()).max());
    dirs.sort_by_key(|d| std::cmp::Reverse(used(d)));

    if first && !(dirs.is_empty() && live.is_empty()) {
        // The old program knew only Hungarian: for those who used it, it stays Hungarian whatever the system's language is.
        settings.language = "hu".into();
    }

    let mut ok = true;
    let mut live = live.into_iter();
    loop {
        let l = live.next();
        let more = l.is_some();
        match import(data_dir, if more { &[] } else { &dirs }, l) {
            // A damaged old file is no obstacle: the old program could not open it either, and it stays in its place.
            Ok(r) => r.failed.iter().for_each(|f| eprintln!("unreadable old file: {f}")),
            Err(_) => ok = false,
        }
        if !more {
            break;
        }
    }
    if first {
        if let Some(v) = dirs.iter().find_map(|d| read_json(&d.join("settings.json"))) {
            settings.adopt_legacy(&v);
        }
        for d in &dirs {
            let own = data_dir.join("google_client.json");
            if !own.exists() {
                let _ = std::fs::copy(d.join("google_client.json"), own);
            }
        }
        if let Some((email, refresh)) = dirs.iter().find_map(|d| token(d)) {
            if crate::google::save_refresh_token(&refresh) {
                settings.account = email;
            }
        }
    }
    // We turn off the old program's start only after taking over successfully, so that the notes are there in any case.
    if ok {
        if command.is_some() {
            if perecix_desktop::autostart::set(app, crate::desktop::NAME, true).is_ok() {
                os::remove_autostart();
            }
        }
        settings.legacy_done = true;
    }
}
