//! Taking over the data of the old Post-it program (v1–v13). We only read the old files and never change them.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::model::Note;
use crate::store::{file_names, read_meta, read_notes, write_meta, write_notes};

/// The notes fetched from the old program running now, and its signed-in account (empty = none).
#[derive(Clone, Debug, Default)]
pub struct Live {
    pub account: String,
    pub notes: Vec<Note>,
}

#[derive(Debug, Default)]
pub struct Report {
    /// How many notes the sets taken over hold in total.
    pub notes: usize,
    /// Files that could not be read.
    pub failed: Vec<String>,
}

#[derive(Default)]
struct Set {
    notes: Vec<Note>,
    deleted: BTreeMap<String, f64>,
    meta: Map<String, Value>,
}

impl Set {
    /// For each note the newer content and the newer look are kept; the place is that of the source seen first.
    fn add(&mut self, notes: Vec<Note>) {
        for n in notes {
            let Some(cur) = self.notes.iter_mut().find(|c| c.id == n.id) else {
                self.notes.push(n);
                continue;
            };
            if n.look_updated > cur.look_updated {
                crate::Look::of(&n).shared().apply(cur);
                cur.look_updated = n.look_updated;
            }
            if n.updated > cur.updated {
                if cur.done != n.done {
                    cur.visible = n.visible;
                }
                (cur.text, cur.done, cur.updated, cur.by) = (n.text, n.done, n.updated, n.by);
            }
        }
    }
}

/// `notes.json` or `notes-<12 hex digits>.json`.
fn is_notes_file(name: &str) -> bool {
    name == "notes.json"
        || name
            .strip_prefix("notes-")
            .and_then(|n| n.strip_suffix(".json"))
            .is_some_and(|k| k.len() == 12 && k.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Whether the folder has any of the old program's notes.
pub fn has_data(dir: &Path) -> bool {
    std::fs::read_dir(dir).map(|d| d.flatten().any(|f| f.file_name().to_str().is_some_and(is_notes_file))).unwrap_or(false)
}

/// Takes over the notes of every source into the target folder, merged with the ones already there. The order of the
/// sources matters: when equally fresh, the earlier one wins.
pub fn import(target: &Path, sources: &[PathBuf], live: Option<Live>) -> io::Result<Report> {
    let mut report = Report::default();
    let mut sets: BTreeMap<String, Set> = BTreeMap::new();
    let mut add_dir = |dir: &Path, sets: &mut BTreeMap<String, Set>| {
        let Ok(files) = std::fs::read_dir(dir) else { return };
        let mut names: Vec<String> = files.flatten().filter_map(|f| f.file_name().into_string().ok()).filter(|n| is_notes_file(n)).collect();
        names.sort();
        for name in names {
            let set = sets.entry(name.clone()).or_default();
            match read_notes(&dir.join(&name)) {
                Ok(notes) => set.add(notes),
                Err(e) => report.failed.push(format!("{}: {e}", dir.join(&name).display())),
            }
            let (deleted, meta) = read_meta(&dir.join(name.replacen("notes", "sync", 1)));
            for (id, t) in deleted {
                let cur = set.deleted.entry(id).or_insert(t);
                *cur = cur.max(t);
            }
            if set.meta.is_empty() {
                set.meta = meta;
            }
        }
    };
    add_dir(target, &mut sets);
    if let Some(l) = live {
        sets.entry(file_names(&l.account).0).or_default().add(l.notes);
    }
    for dir in sources {
        add_dir(dir, &mut sets);
    }
    std::fs::create_dir_all(target)?;
    for (name, mut set) in sets {
        let deleted = &set.deleted;
        set.notes.retain(|n| deleted.get(&n.id).is_none_or(|t| n.updated > *t));
        let notes = &set.notes;
        set.deleted.retain(|id, _| !notes.iter().any(|n| &n.id == id));
        // Without Drive's last seen version, the first sync is sure to download and merge.
        set.meta.remove("version");
        write_notes(&target.join(&name), &set.notes)?;
        write_meta(&target.join(name.replacen("notes", "sync", 1)), &set.deleted, &set.meta)?;
        report.notes += set.notes.len();
    }
    Ok(report)
}

/// From the entry of the automatic start (`"…\pythonw.exe" "…\postit_server.py" --no-browser`), the folder of the
/// program run from source. For an installed version (`"…\Post-it.exe" --no-browser`) there is none.
pub fn source_dir_from_command(cmd: &str) -> Option<PathBuf> {
    let script = cmd.split('"').find(|p| p.to_lowercase().ends_with(".py"))?;
    let cut = script.rfind(['\\', '/'])?;
    Some(PathBuf::from(&script[..cut]))
}
