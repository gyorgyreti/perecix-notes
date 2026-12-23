//! A cetlik tárolása. Minden Google-fióknak saját cetlikészlete van a gépen (`notes-<kivonat>.json` és
//! `sync-<kivonat>.json`), bejelentkezés nélkül a `notes.json` él. A fájlnevek és a szerkezet a régi
//! Post-it programéi.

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
    /// A bejelentkezett fiók: a módosításokhoz ez kerül szerzőnek.
    pub author: String,
    /// Az utolsó mentési hiba, ha volt (a felület kiírja).
    pub save_error: Option<String>,
}

/// Mi változott egy módosításnál.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Change {
    pub any: bool,
    /// Olyan változás, amit a szinkronnak is vinnie kell.
    pub synced: bool,
}

/// Írás ideiglenes fájlon át, hogy félbeszakadáskor se sérüljön a régi. Windowson egy víruskereső vagy
/// indexelő egy pillanatra foghatja a célfájlt, ezért a cserét többször próbáljuk.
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

/// A fiók fájljainak neve. Az e-mail-cím kivonata áll benne, nem maga a cím.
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
    let items = v.as_array().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "nem lista"))?;
    let mut out: Vec<Note> = Vec::new();
    for n in items.iter().filter_map(Note::from_value) {
        if !out.iter().any(|o| o.id == n.id) {
            out.push(n);
        }
    }
    Ok(out)
}

/// A `sync*.json`: (törlések ideje, a többi mező).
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
                // Az utolsó jó állapot másolata: ha a fájl később megsérülne, ebből folytatjuk.
                let _ = std::fs::copy(&data, data.with_extension("json.bak"));
                n
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(e) => {
                // Sérült fájl: félretesszük, nem írjuk felül.
                let aside = data.with_extension(format!("json.hibas-{}", now() as i64));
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

    /// Átváltás egy fiók cetlijeire (üres = a helyi készlet). A gép legelső bejelentkezésekor a meglévő
    /// helyi cetlik ehhez a fiókhoz kerülnek. A visszaadott azonosítók ablakait frissíteni kell.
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
            // Csak akkor ürítjük a helyi készletet, ha az új helyen már biztosan megvan.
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

    // --- szinkron ---

    pub fn remote_version(&self) -> Option<&str> {
        self.meta.get("version").and_then(Value::as_str)
    }

    pub fn set_remote_version(&mut self, v: Option<String>) {
        if self.remote_version() != v.as_deref() {
            self.meta.insert("version".into(), json!(v));
            self.save_meta();
        }
    }

    /// A helyi állapot a szinkronhoz.
    pub fn sync_view(&self) -> Notes {
        let mut out: Notes = self.deleted.iter().map(|(id, t)| (id.clone(), Entry::deleted(*t))).collect();
        for n in &self.notes {
            out.insert(n.id.clone(), Entry::of(n));
        }
        out
    }

    /// A szinkronban nyertes távoli bejegyzések átvétele. Ha közben helyben frissebb módosítás történt,
    /// az marad (a következő szinkron feltölti). A visszaadott azonosítók ablakait frissíteni kell.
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
                // Új cetli egy másik gépről: az ottani megjelenéssel és hellyel indul.
                None => {
                    let mut n = Note { id: id.clone(), visible: !e.done, look_updated: e.look_updated, ..Note::default() };
                    e.look.apply(&mut n);
                    self.notes.push(n);
                    self.notes.last_mut().expect("most került bele")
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
