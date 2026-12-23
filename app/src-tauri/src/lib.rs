//! Perecix Notes: cetlik a képernyőn, minden ablak felett, és ugyanazok a cetlik a telefonon.
//!
//! Közös a két programban: a szinkron (`google`), a beállítások, a szövegek és a `notes-core`. Asztalon a
//! `desktop` indít, telefonon a `mobile`; az állapotuk (`state`) és a géptől kért dolgok (`platform`) külön fájl.

mod google;
mod i18n;
mod settings;

#[cfg(desktop)]
mod autostart;
#[cfg(desktop)]
mod commands;
#[cfg(desktop)]
mod desktop;
#[cfg(desktop)]
mod hotkeys;
#[cfg(desktop)]
mod legacy;
#[cfg(desktop)]
mod menus;
#[cfg(desktop)]
mod native;
#[cfg(desktop)]
mod platform;
#[cfg(desktop)]
mod state;
#[cfg(desktop)]
mod updater;
#[cfg(desktop)]
mod windows;

#[cfg(mobile)]
mod mobile;
#[cfg(mobile)]
use mobile::{platform, state};

#[cfg(all(test, desktop))]
#[path = "mobile/release.rs"]
mod mobile_release;

#[cfg(desktop)]
pub use desktop::run;
#[cfg(mobile)]
pub use mobile::run;
