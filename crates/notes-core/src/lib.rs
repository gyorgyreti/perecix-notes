//! The core of Perecix Notes: the notes' data model, storage, Google sync, taking over the old Post-it program's
//! data, and the windows' geometry. It does not depend on the interface, so phones can use it too.

pub mod arrange;
pub mod extras;
pub mod geometry;
pub mod legacy;
pub mod model;
pub mod remind;
pub mod resume;
pub mod store;
pub mod sync;
#[cfg(test)]
mod tests;

pub use model::{Look, Note, Patch};
pub use remind::Remind;
pub use store::Store;

/// Unix time in seconds, with millisecond precision (the saved files and Drive use this too).
pub fn now() -> f64 {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs_f64();
    (t * 1000.0).round() / 1000.0
}
