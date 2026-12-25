//! Perecix Notes: sticky notes on the screen, above every window, and the same notes on the phone.
//!
//! Shared by the two apps: syncing (`google`), the settings, the texts and `notes-core`. On desktops `desktop` starts
//! it, on phones `mobile`; their state (`state`) and what they ask of the machine (`platform`) are separate files.

mod google;
mod i18n;
mod settings;

#[cfg(desktop)]
mod autostart;
#[cfg(desktop)]
mod commands;
#[cfg(desktop)]
mod desktop;
#[cfg(feature = "drive")]
mod drive;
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
mod tab;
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
