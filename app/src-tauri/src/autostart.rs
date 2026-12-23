//! Indítás a rendszerrel, mindig csak az aktuális felhasználónak.

pub const ARG: &str = "--autostart";

/// Windowson közvetlenül írjuk a beállításjegyzéket: a Tauri bővítménye rendszergazdaként futtatva az egész gépnek
/// állítaná be, és azt az eltávolító nem törölné. A név ugyanaz, amit az eltávolító töröl (productName).
#[cfg(windows)]
mod imp {
    use std::io::{ErrorKind, Result};
    use tauri::AppHandle;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};
    use winreg::RegKey;

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    /// Itt jegyzi a Feladatkezelő, ha a felhasználó ott kapcsolta ki az indulást.
    const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    const NAME: &str = "Perecix Notes";

    fn delete(key: &str) -> Result<()> {
        match RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(key, KEY_SET_VALUE).and_then(|k| k.delete_value(NAME)) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    pub fn is_enabled(_app: &AppHandle) -> bool {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let on = hkcu.open_subkey(RUN).and_then(|k| k.get_value::<String, _>(NAME)).is_ok();
        // A letiltott bejegyzés első bájtja páratlan.
        let blocked = hkcu.open_subkey(APPROVED).and_then(|k| k.get_raw_value(NAME)).is_ok_and(|v| v.bytes.first().is_some_and(|b| b & 1 == 1));
        on && !blocked
    }

    pub fn set(_app: &AppHandle, on: bool) -> Result<()> {
        delete(APPROVED)?;
        if !on {
            return delete(RUN);
        }
        let command = format!("\"{}\" {}", std::env::current_exe()?.display(), super::ARG);
        RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?.0.set_value(NAME, &command)
    }
}

#[cfg(not(windows))]
mod imp {
    use tauri::AppHandle;
    use tauri_plugin_autostart::ManagerExt;

    pub fn is_enabled(app: &AppHandle) -> bool {
        app.autolaunch().is_enabled().unwrap_or(false)
    }

    pub fn set(app: &AppHandle, on: bool) -> Result<(), tauri_plugin_autostart::Error> {
        let al = app.autolaunch();
        if on {
            al.enable()
        } else {
            al.disable()
        }
    }
}

pub use imp::*;
