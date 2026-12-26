//! What a note has beyond the fields of the old Post-it program: its type, its reminder, whether it is folded, and the
//! notes in the trash. The versions before 1.3 drop the fields they don't know and write the whole `postit.json` again,
//! so these are in a file of their own, on Drive and on the computer too: they never touch that one.
//!
//! Every field has a time of its own and the newer one wins. A field this version does not know is kept as it is.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::sync::{valid_id, TOMBSTONE_SECS};

pub const FILE_NAME: &str = "notes-extras.json";
/// How long a deleted note stays in the trash.
pub const TRASH_SECS: f64 = 30.0 * 86400.0;

pub const KIND: &str = "kind";
pub const REMIND: &str = "remind";
pub const FOLDED: &str = "folded";
pub const RICH: &str = "rich";
pub const TRASH: &str = "trash";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub v: Value,
    pub t: f64,
}

pub type Fields = BTreeMap<String, Field>;
pub type Extras = BTreeMap<String, Fields>;

pub fn parse(bytes: &[u8]) -> Extras {
    let doc: Value = serde_json::from_slice(bytes).unwrap_or_default();
    let Some(notes) = doc.get("notes").and_then(Value::as_object) else { return Extras::new() };
    let fields = |v: &Value| -> Fields { v.as_object().into_iter().flatten().filter_map(|(k, f)| Some((k.clone(), Field::deserialize(f).ok()?))).collect() };
    notes.iter().filter(|(id, _)| valid_id(id)).map(|(id, v)| (id.clone(), fields(v))).filter(|(_, f)| !f.is_empty()).collect()
}

pub fn build(extras: &Extras) -> Vec<u8> {
    json!({ "format": 1, "notes": extras }).to_string().into_bytes()
}

/// For each field the newer one; when equally new, the remote one.
pub fn merge(local: &Extras, remote: &Extras) -> Extras {
    let mut out = remote.clone();
    for (id, fields) in local {
        let theirs = out.entry(id.clone()).or_default();
        for (name, f) in fields {
            if theirs.get(name).is_none_or(|r| f.t > r.t) {
                theirs.insert(name.clone(), f.clone());
            }
        }
    }
    out
}

/// Empties the trash of what has been there for too long, and forgets the notes that have long been gone.
pub fn prune(extras: &mut Extras, alive: &BTreeSet<&str>, now: f64) {
    for (id, fields) in extras.iter_mut() {
        if let Some(f) = fields.get_mut(TRASH).filter(|f| f.t < now - TRASH_SECS) {
            f.v = Value::Null;
            if !alive.contains(id.as_str()) {
                fields.retain(|name, _| name == TRASH);
            }
        }
    }
    extras.retain(|id, fields| alive.contains(id.as_str()) || fields.values().any(|f| f.t >= now - TOMBSTONE_SECS));
}
