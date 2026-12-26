//! Storing the notes. Every Google account has its own set of notes on the computer (`notes-<digest>.json` and
//! `sync-<digest>.json`), without a sign-in `notes.json` is used. The file names and the structure are those of
//! the old Post-it program.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, Map, Value};
use chrono::NaiveDateTime;
use sha2::{Digest, Sha256};

use crate::model::{clean_rich, natural_tilt, new_id, Look, Note, Patch};
use crate::extras::{self, Extras, Field};
use crate::now;
use crate::remind::{local_now, Remind};
use crate::sync::{parse_entry, Entry, Notes};

pub struct Store {
    dir: PathBuf,
    account: String,
    notes: Vec<Note>,
    deleted: BTreeMap<String, f64>,
    meta: Map<String, Value>,
    extras: Extras,
    /// The extras have a change that is not on Drive yet.
    extras_dirty: bool,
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

/// A deleted note that can still be brought back.
#[derive(Clone, Debug, Serialize)]
pub struct Trashed {
    #[serde(flatten)]
    pub note: Note,
    pub deleted_at: f64,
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

pub fn extras_name(account: &str) -> String {
    file_names(account).0.replacen("notes", "extras", 1)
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
    write_atomic(path, &serde_json::to_vec_pretty(&notes.iter().map(Note::plain).collect::<Vec<_>>())?)
}

pub fn write_meta(path: &Path, deleted: &BTreeMap<String, f64>, meta: &Map<String, Value>) -> io::Result<()> {
    let mut m = meta.clone();
    m.insert("deleted".into(), json!(deleted));
    write_atomic(path, &serde_json::to_vec_pretty(&m)?)
}

fn is_due(n: &Note, now: NaiveDateTime) -> bool {
    !n.done && n.remind.as_ref().is_some_and(|r| r.is_due(now))
}

impl Store {
    pub fn open(dir: &Path) -> Self {
        let mut s = Self {
            dir: dir.to_path_buf(),
            account: String::new(),
            notes: Vec::new(),
            deleted: BTreeMap::new(),
            meta: Map::new(),
            extras: Extras::new(),
            extras_dirty: true,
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
        let path = self.extras_path();
        let read = |p: &Path| std::fs::read(p).ok().filter(|b| serde_json::from_slice::<Value>(b).is_ok());
        self.extras = match read(&path) {
            Some(b) => {
                let _ = std::fs::copy(&path, path.with_extension("json.bak"));
                extras::parse(&b)
            }
            None => read(&path.with_extension("json.bak")).map(|b| extras::parse(&b)).unwrap_or_default(),
        };
        self.extras_dirty = true;
        self.dress();
        self.tick(local_now());
    }

    fn extras_path(&self) -> PathBuf {
        self.dir.join(extras_name(&self.account))
    }

    fn save_extras(&mut self) {
        if let Err(e) = write_atomic(&self.extras_path(), &extras::build(&self.extras)) {
            self.save_error = Some(e.to_string());
        }
    }

    /// Gives the notes what the extras hold of them. Returns the notes that have changed by it.
    fn dress(&mut self) -> Vec<String> {
        let mut changed = Vec::new();
        for n in &mut self.notes {
            let fields = self.extras.get(&n.id);
            let v = |name: &str| fields.and_then(|f| f.get(name)).map(|f| &f.v);
            let kind = v(extras::KIND).and_then(Value::as_str).unwrap_or_default();
            let remind = v(extras::REMIND).and_then(Remind::clean);
            let folded = v(extras::FOLDED).and_then(Value::as_bool).unwrap_or(false);
            let rich = v(extras::RICH).and_then(clean_rich);
            if n.kind != kind || n.remind != remind || n.folded != folded || n.rich != rich {
                (n.kind, n.remind, n.folded, n.rich) = (kind.into(), remind, folded, rich);
                changed.push(n.id.clone());
            }
        }
        changed
    }

    fn set_extra(&mut self, id: &str, name: &str, v: Value) {
        let fields = self.extras.entry(id.into()).or_default();
        // Another computer's clock may be ahead: what is done here after its change is newer all the same.
        let t = fields.get(name).map_or(now(), |f| now().max(f.t + 0.001));
        fields.insert(name.into(), Field { v, t });
        self.extras_dirty = true;
    }

    /// Writes down what has changed of a note among the extras.
    fn keep_extras(&mut self, old: &Note, new: &Note) -> bool {
        let mut any = false;
        for (name, was, is) in [
            (extras::KIND, json!(old.kind), json!(new.kind)),
            (extras::REMIND, json!(old.remind), json!(new.remind)),
            (extras::FOLDED, json!(old.folded), json!(new.folded)),
            (extras::RICH, json!(old.rich), json!(new.rich)),
        ] {
            if was != is {
                self.set_extra(&new.id, name, is);
                any = true;
            }
        }
        if any {
            self.save_extras();
        }
        any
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
            self.save_extras();
            // We empty the local set only when it is surely there in the new place.
            if self.save_error.is_none() {
                let _ = write_notes(&local_notes, &[]);
                let _ = write_meta(&local_meta, &BTreeMap::new(), &Map::new());
                let _ = write_atomic(&self.dir.join(extras_name("")), &extras::build(&Extras::new()));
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
        while self.get(&n.id).is_some() || self.deleted.contains_key(&n.id) || self.extras.contains_key(&n.id) {
            n.id = new_id();
        }
        patch.apply(&mut n);
        n.updated = now();
        n.by = self.author.clone();
        n.due = is_due(&n, local_now());
        self.keep_extras(&Note::default(), &n);
        self.notes.push(n.clone());
        self.save();
        n
    }

    pub fn update(&mut self, id: &str, patch: &Patch) -> Change {
        let author = self.author.clone();
        let Some(n) = self.notes.iter_mut().find(|n| n.id == id) else { return Change::default() };
        let old = n.clone();
        patch.apply(n);
        if old.done && !n.done && patch.remind.is_none() {
            // Brought back after its reminder: it does not speak at once.
            let now = local_now();
            if let Some(r) = n.remind.take() {
                n.remind = if r.is_due(now) { r.next(now) } else { Some(r) };
            }
        }
        n.due = is_due(n, local_now());
        if *n == old {
            return Change::default();
        }
        let new = n.clone();
        let content = n.text != old.text || n.done != old.done;
        let look = Look::of(n).shared() != Look::of(&old).shared();
        if content {
            n.updated = now();
            n.by = author;
        }
        if look {
            n.look_updated = now();
        }
        let extra = self.keep_extras(&old, &new);
        self.save();
        Change { any: true, synced: content || look || extra }
    }

    /// The ✓: the note is done. If it is just being reminded of and comes again, only this time is.
    pub fn finish(&mut self, id: &str) -> Change {
        let now = local_now();
        let next = self.get(id).filter(|n| is_due(n, now)).and_then(|n| n.remind.as_ref()?.next(now));
        self.update(id, &match next {
            Some(r) => Patch { remind: Some(Some(r)), ..Patch::default() },
            None => Patch { done: Some(true), visible: Some(false), ..Patch::default() },
        })
    }

    /// Time goes on: which notes' reminders have begun (or ceased) to speak.
    pub fn tick(&mut self, now: NaiveDateTime) -> Vec<String> {
        let mut changed = Vec::new();
        for n in &mut self.notes {
            let due = is_due(n, now);
            if n.due != due {
                n.due = due;
                changed.push(n.id.clone());
            }
        }
        changed
    }

    /// Into the trash; an empty note is gone at once.
    pub fn delete(&mut self, id: &str) -> bool {
        let Some(i) = self.notes.iter().position(|n| n.id == id) else { return false };
        // First it is put in the trash, then it is taken from the notes: it is never in neither of them.
        if !self.notes[i].text.trim().is_empty() {
            let e = Entry::of(&self.notes[i]);
            self.set_extra(id, extras::TRASH, json!(e));
            self.save_extras();
        }
        self.notes.remove(i);
        self.deleted.insert(id.into(), now());
        self.save_meta();
        self.save();
        true
    }

    // --- trash ---

    /// The notes in the trash, the one deleted last comes first.
    pub fn trash(&self) -> Vec<Trashed> {
        let mut out: Vec<Trashed> = self.extras.keys().filter_map(|id| self.trashed(id)).collect();
        out.sort_by(|a, b| b.deleted_at.total_cmp(&a.deleted_at));
        out
    }

    fn trashed(&self, id: &str) -> Option<Trashed> {
        // One changed on another computer after it was deleted here lives on.
        if self.get(id).is_some() {
            return None;
        }
        let fields = self.extras.get(id)?;
        let f = fields.get(extras::TRASH).filter(|f| f.t >= now() - extras::TRASH_SECS)?;
        let e = parse_entry(&f.v)?;
        let mut note = Note { id: id.into(), text: e.text, done: e.done, visible: !e.done, by: e.by, ..Note::default() };
        e.look.apply(&mut note);
        note.kind = fields.get(extras::KIND).and_then(|f| f.v.as_str()).unwrap_or_default().into();
        note.remind = fields.get(extras::REMIND).and_then(|f| Remind::clean(&f.v));
        note.folded = fields.get(extras::FOLDED).and_then(|f| f.v.as_bool()).unwrap_or(false);
        note.rich = fields.get(extras::RICH).and_then(|f| clean_rich(&f.v));
        Some(Trashed { note, deleted_at: f.t })
    }

    /// Brings a note back from the trash.
    pub fn restore(&mut self, id: &str) -> bool {
        let Some(Trashed { mut note, .. }) = self.trashed(id) else { return false };
        (note.updated, note.look_updated) = (now(), now());
        note.by = self.author.clone();
        note.due = is_due(&note, local_now());
        self.notes.push(note);
        self.save();
        self.deleted.remove(id);
        self.save_meta();
        self.set_extra(id, extras::TRASH, Value::Null);
        self.save_extras();
        true
    }

    /// Deletes notes of the trash for good.
    pub fn purge(&mut self, ids: &[String]) {
        for id in ids {
            if self.trashed(id).is_some() {
                self.set_extra(id, extras::TRASH, Value::Null);
                if self.extras.get(id).is_some_and(|f| f.contains_key(extras::RICH)) {
                    self.set_extra(id, extras::RICH, Value::Null);
                }
            }
        }
        self.save_extras();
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
        self.dress();
        self.tick(local_now());
        self.save_meta();
        if !changed.is_empty() {
            self.save();
        }
        changed
    }

    pub fn extras_version(&self) -> Option<&str> {
        self.meta.get("extras_version").and_then(Value::as_str)
    }

    pub fn set_extras_version(&mut self, v: Option<String>) {
        if self.extras_version() != v.as_deref() {
            self.meta.insert("extras_version".into(), json!(v));
            self.save_meta();
        }
    }

    pub fn extras_dirty(&self) -> bool {
        self.extras_dirty
    }

    pub fn set_extras_dirty(&mut self, on: bool) {
        self.extras_dirty = on;
    }

    /// Merges the extras on Drive into ours: (what both have to be, the notes to be refreshed, whether the trash is another).
    pub fn merge_extras(&mut self, remote: &Extras) -> (Extras, Vec<String>, bool) {
        let mut all = extras::merge(&self.extras, remote);
        extras::prune(&mut all, &self.notes.iter().map(|n| n.id.as_str()).collect(), now());
        if all == self.extras {
            return (all, Vec::new(), false);
        }
        self.extras = all.clone();
        self.save_extras();
        let changed = self.dress();
        self.tick(local_now());
        (all, changed, true)
    }

    pub fn prune_deleted(&mut self, cutoff: f64) {
        let before = self.deleted.len();
        self.deleted.retain(|_, t| *t >= cutoff);
        if self.deleted.len() != before {
            self.save_meta();
        }
    }
}
