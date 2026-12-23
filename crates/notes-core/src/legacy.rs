//! A régi Post-it program (v1–v13) adatainak átvétele. A régi fájlokat csak olvassuk, soha nem módosítjuk.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::model::Note;
use crate::store::{file_names, read_meta, read_notes, write_meta, write_notes};

/// Az éppen futó régi programtól lekért cetlik és a bejelentkezett fiókja (üres = nincs).
#[derive(Clone, Debug, Default)]
pub struct Live {
    pub account: String,
    pub notes: Vec<Note>,
}

#[derive(Debug, Default)]
pub struct Report {
    /// Hány cetli van az átvett készletekben összesen.
    pub notes: usize,
    /// Fájlok, amelyeket nem sikerült elolvasni.
    pub failed: Vec<String>,
}

#[derive(Default)]
struct Set {
    notes: Vec<Note>,
    deleted: BTreeMap<String, f64>,
    meta: Map<String, Value>,
}

impl Set {
    /// Cetlinként a frissebb tartalom és a frissebb megjelenés marad; a hely az elsőként látott forrásé.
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

/// `notes.json` vagy `notes-<12 hexa jegy>.json`.
fn is_notes_file(name: &str) -> bool {
    name == "notes.json"
        || name
            .strip_prefix("notes-")
            .and_then(|n| n.strip_suffix(".json"))
            .is_some_and(|k| k.len() == 12 && k.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Van-e a mappában a régi program cetlijeiből.
pub fn has_data(dir: &Path) -> bool {
    std::fs::read_dir(dir).map(|d| d.flatten().any(|f| f.file_name().to_str().is_some_and(is_notes_file))).unwrap_or(false)
}

/// Az összes forrás cetlijeinek átvétele a célmappába, a már ott lévőkkel összefésülve. A források sorrendje
/// számít: azonos frissességnél az előbbi nyer.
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
        // A Drive legutóbb látott változata nélkül az első szinkron biztosan letölt és összefésül.
        set.meta.remove("version");
        write_notes(&target.join(&name), &set.notes)?;
        write_meta(&target.join(name.replacen("notes", "sync", 1)), &set.deleted, &set.meta)?;
        report.notes += set.notes.len();
    }
    Ok(report)
}

/// Az automatikus indítás bejegyzéséből (`"…\pythonw.exe" "…\postit_server.py" --no-browser`) a forrásból
/// futtatott program mappája. Telepített változatnál (`"…\Post-it.exe" --no-browser`) nincs ilyen.
pub fn source_dir_from_command(cmd: &str) -> Option<PathBuf> {
    let script = cmd.split('"').find(|p| p.to_lowercase().ends_with(".py"))?;
    let cut = script.rfind(['\\', '/'])?;
    Some(PathBuf::from(&script[..cut]))
}
