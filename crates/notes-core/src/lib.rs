//! A Perecix Notes magja: a cetlik adatmodellje, tárolása, Google-szinkronja, a régi Post-it program
//! adatainak átvétele és az ablakok geometriája. Nem függ a felülettől, ezért telefonon is használható.

pub mod arrange;
pub mod geometry;
pub mod legacy;
pub mod model;
pub mod resume;
pub mod store;
pub mod sync;
#[cfg(test)]
mod tests;

pub use model::{Look, Note, Patch};
pub use store::Store;

/// Unix-idő másodpercben, ezredmásodperces pontossággal (a mentett fájlok és a Drive is ezt használja).
pub fn now() -> f64 {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs_f64();
    (t * 1000.0).round() / 1000.0
}
