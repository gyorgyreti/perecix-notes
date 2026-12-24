//! Storing the notes. Every Google account has its own set of notes on the computer (`notes-<digest>.json` and
//! `sync-<digest>.json`), without a sign-in `notes.json` is used. The file names and the structure are those of
//! the old Post-it program.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::model::{natural_tilt, new_id, Look, Note, Patch};
use crate::now;
use crate::sync::{Entry, Notes};

pub struct Store {
    dir: PathBuf,
    account: String,
    notes: Vec<Note>,
    deleted: BTreeMap<String, f64>,
    meta: Map<String, Value>,
    /// The signed-in account: it is noted as the author of changes.
    pub author: String,
    /// The last save error, if there was one (the interface shows it).
    pub save_error: Option<String>,
}

/// What has changed in a modification.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Change {
    pub any: bool,
    /// A change that syncing has to carry too.
    pub synced: bool,
}

/// Writes through a temporary file, so that an interruption does not damage the old one. On Windows a virus scanner or
/// indexer may hold the target file for a moment, so we try the swap several times.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    {
        use io::Write;
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    let mut wait = 50;
    loop {
        match std::fs::rename(&tmp, path) {
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied && wait <= 400 => {
                std::thread::sleep(std::time::Duration::from_millis(wait));
                wait += 50;
            }
            r => return r,
        }
    }
}

/// The names of the account's files. They hold a digest of the e-mail address, not the address itself.
pub fn file_names(account: &str) -> (String, String) {
    if account.is_empty() {
        return ("notes.json".into(), "sync.json".into());
    }
    let hash = Sha256::digest(account.trim().to_lowercase().as_bytes());
    let key: String = hash.iter().take(6).map(|b| format!("{b:02x}")).collect();
    (format!("notes-{key}.json"), format!("sync-{key}.json"))
}

pub fn read_notes(path: &Path) -> io::Result<Vec<Note>> {
    let v: Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let items = v.as_array().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "not a list"))?;
    let mut out: Vec<Note> = Vec::new();
    for n in items.iter().filter_map(Note::from_value) {
        if !out.iter().any(|o| o.id == n.id) {
            out.push(n);
        }
    }
    Ok(out)
}

/// The `sync*.json`: (times of deletions, the other fields).
pub fn read_meta(path: &Path) -> (BTreeMap<String, f64>, Map<String, Value>) {
    let mut meta = std::fs::read(path).ok().and_then(|b| serde_json::from_slice::<Map<String, Value>>(&b).ok()).unwrap_or_default();
    let deleted = match meta.remove("deleted") {
        Some(Value::Object(d)) => d.into_iter().filter_map(|(k, v)| Some((k, v.as_f64()?))).collect(),
        _ => BTreeMap::new(),
    };
    (deleted, meta)
}

pub fn write_notes(path: &Path, notes: &[Note]) -> io::Result<()> {
    write_atomic(path, &serde_json::to_vec_pretty(notes)?)
}

pub fn write_meta(path: &Path, deleted: &BTreeMap<String, f64>, meta: &Map<String, Value>) -> io::Result<()> {
    let mut m = meta.clone();
    m.insert("deleted".into(), json!(deleted));
    write_atomic(path, &serde_json::to_vec_pretty(&m)?)
}

impl Store {
    pub fn open(dir: &Path) -> Self {
        let mut s = Self {
            dir: dir.to_path_buf(),
            account: String::new(),
            notes: Vec::new(),
            deleted: BTreeMap::new(),
            meta: Map::new(),
            author: String::new(),
            save_error: None,
        };
        s.load();
        s
    }

    fn paths(&self) -> (PathBuf, PathBuf) {
        let (n, m) = file_names(&self.account);
        (self.dir.join(n), self.dir.join(m))
    }

    fn load(&mut self) {
        let (data, meta) = self.paths();
        self.notes = match read_notes(&data) {
            Ok(n) => {
                // A copy of the last good state: if the file gets damaged later, we go on from this.
                let _ = std::fs::copy(&data, data.with_extension("json.bak"));
                n
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(e) => {
                // Damaged file: we put it aside and do not overwrite it.
                let aside = data.with_extension(format!("json.damaged-{}", now() as i64));
                let _ = std::fs::rename(&data, &aside);
                self.save_error = Some(e.to_string());
                read_notes(&data.with_extension("json.bak")).unwrap_or_default()
            }
        };
        (self.deleted, self.meta) = read_meta(&meta);
    }

    fn save(&mut self) {
        let r = write_notes(&self.paths().0, &self.notes);
        self.save_error = r.err().map(|e| e.to_string());
    }

    fn save_meta(&mut self) {
        if let Err(e) = write_meta(&self.paths().1, &self.deleted, &self.meta) {
            self.save_error = Some(e.to_string());
        }
    }

    pub fn account(&self) -> &str {
        &self.account
    }

    fn has_account_files(&self) -> bool {
        std::fs::read_dir(&self.dir)
            .map(|d| d.flatten().any(|f| f.file_name().to_str().is_some_and(|n| n.starts_with("notes-") && n.ends_with(".json"))))
            .unwrap_or(false)
    }

    /// Switches to an account's notes (empty = the local set). At the computer's very first sign-in the existing
    /// local notes go to that account. The windows of the returned identifiers have to be refreshed.
    pub fn use_account(&mut self, account: &str) -> Vec<String> {
        let account = account.trim().to_lowercase();
        if account == self.account {
            return Vec::new();
        }
        let target = self.dir.join(file_names(&account).0);
        if !account.is_empty() && self.account.is_empty() && !target.exists() && !self.has_account_files() {
            let (local_notes, local_meta) = self.paths();
            self.account = account;
            self.save();
            self.save_meta();
            // We empty the local set only when it is surely there in the new place.
            if self.save_error.is_none() {
                let _ = write_notes(&local_notes, &[]);
                let _ = write_meta(&local_meta, &BTreeMap::new(), &Map::new());
            }
            return Vec::new();
        }
        let mut ids = self.ids();
        self.account = account;
        self.load();
        for id in self.ids() {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    }

    pub fn notes(&self) -> &[Note] {
        &self.notes
    }

    pub fn ids(&self) -> Vec<String> {
        self.notes.iter().map(|n| n.id.clone()).collect()
    }

    pub fn get(&self, id: &str) -> Option<&Note> {
        self.notes.iter().find(|n| n.id == id)
    }

    pub fn create(&mut self, patch: &Patch) -> Note {
        let mut n = Note { id: new_id(), rotation: natural_tilt(4.0), ..Note::default() };
        while self.get(&n.id).is_some() || self.deleted.contains_key(&n.id) {
            n.id = new_id();
        }
        patch.apply(&mut n);
        n.updated = now();
        n.by = self.author.clone();
        self.notes.push(n.clone());
        self.save();
        n
    }

    pub fn update(&mut self, id: &str, patch: &Patch) -> Change {
        let author = self.author.clone();
        let Some(n) = self.notes.iter_mut().find(|n| n.id == id) else { return Change::default() };
        let old = n.clone();
        patch.apply(n);
        if *n == old {
            return Change::default();
        }
        let content = n.text != old.text || n.done != old.done;
        let look = Look::of(n).shared() != Look::of(&old).shared();
        if content {
            n.updated = now();
            n.by = author;
        }
        if look {
            n.look_updated = now();
        }
        self.save();
        Change { any: true, synced: content || look }
    }

    pub fn delete(&mut self, id: &str) -> bool {
        let before = self.notes.len();
        self.notes.retain(|n| n.id != id);
        if self.notes.len() == before {
            return false;
        }
        self.deleted.insert(id.into(), now());
        self.save_meta();
        self.save();
        true
    }

    // --- syncing ---

    pub fn remote_version(&self) -> Option<&str> {
        self.meta.get("version").and_then(Value::as_str)
    }

    pub fn set_remote_version(&mut self, v: Option<String>) {
        if self.remote_version() != v.as_deref() {
            self.meta.insert("version".into(), json!(v));
            self.save_meta();
        }
    }

    /// The local state for syncing.
    pub fn sync_view(&self) -> Notes {
        let mut out: Notes = self.deleted.iter().map(|(id, t)| (id.clone(), Entry::deleted(*t))).collect();
        for n in &self.notes {
            out.insert(n.id.clone(), Entry::of(n));
        }
        out
    }

    /// Takes over the remote entries that won in a sync. If a newer change was made locally meanwhile,
    /// that one stays (the next sync uploads it). The windows of the returned identifiers have to be refreshed.
    pub fn apply_remote(&mut self, entries: &Notes) -> Vec<String> {
        let mut changed = Vec::new();
        for (id, e) in entries {
            let pos = self.notes.iter().position(|n| &n.id == id);
            if e.deleted || pos.is_none() {
                let mine = pos.map(|i| self.notes[i].updated).or_else(|| self.deleted.get(id).copied()).unwrap_or(0.0);
                if e.updated < mine {
                    continue;
                }
            }
            if e.deleted {
                self.deleted.insert(id.clone(), e.updated);
                if let Some(i) = pos {
                    self.notes.remove(i);
                    changed.push(id.clone());
                }
                continue;
            }
            self.deleted.remove(id);
            let n = match pos {
                // A new note from another computer: it starts with the look and place it has there.
                None => {
                    let mut n = Note { id: id.clone(), visible: !e.done, look_updated: e.look_updated, ..Note::default() };
                    e.look.apply(&mut n);
                    self.notes.push(n);
                    self.notes.last_mut().expect("it was just added")
                }
                Some(i) => {
                    let n = &mut self.notes[i];
                    if e.look_updated >= n.look_updated {
                        e.look.shared().apply(n);
                        n.look_updated = e.look_updated;
                    }
                    if e.updated < n.updated {
                        changed.push(id.clone());
                        continue;
                    }
                    if n.done != e.done {
                        n.visible = !e.done;
                    }
                    n
                }
            };
            n.text = e.text.clone();
            n.done = e.done;
            n.updated = e.updated;
            n.by = e.by.clone();
            changed.push(id.clone());
        }
        self.save_meta();
        if !changed.is_empty() {
            self.save();
        }
        changed
    }

    pub fn prune_deleted(&mut self, cutoff: f64) {
        let before = self.deleted.len();
        self.deleted.retain(|_, t| *t >= cutoff);
        if self.deleted.len() != before {
            self.save_meta();
        }
    }
}
