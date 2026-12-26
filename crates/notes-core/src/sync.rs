//! Merging with the `postit.json` on Drive (format 1). For each note the newer change wins, the content and the shared
//! look separately. Deletions are remembered for 90 days, so that another computer does not bring them back.
//! The file's name and structure are those of the old Post-it program: the two programs see the same notes.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

use parking_lot::Mutex;
use serde::Serialize;
use serde_json::{json, Value};

use crate::model::{Look, Note};
use crate::{extras, now, Store};

pub const FILE_NAME: &str = "postit.json";
pub const TOMBSTONE_SECS: f64 = 90.0 * 86400.0;

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub deleted: bool,
    pub updated: f64,
    pub text: String,
    pub done: bool,
    pub by: String,
    pub look: Look,
    pub look_updated: f64,
}

pub type Notes = BTreeMap<String, Entry>;

impl Serialize for Entry {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Out<'a> {
            #[serde(skip_serializing_if = "is_false")]
            deleted: bool,
            updated: f64,
            #[serde(skip_serializing_if = "Option::is_none", flatten)]
            live: Option<Live<'a>>,
        }
        #[derive(Serialize)]
        struct Live<'a> {
            text: &'a str,
            done: bool,
            by: &'a str,
            look: &'a Look,
            look_updated: f64,
        }
        let live = (!self.deleted).then_some(Live { text: &self.text, done: self.done, by: &self.by, look: &self.look, look_updated: self.look_updated });
        Out { deleted: self.deleted, updated: self.updated, live }.serialize(s)
    }
}

impl Entry {
    pub fn deleted(updated: f64) -> Self {
        Self { deleted: true, updated, ..Self::default() }
    }

    pub fn of(n: &Note) -> Self {
        Self { deleted: false, updated: n.updated, text: n.text.clone(), done: n.done, by: n.by.clone(), look: Look::of(n), look_updated: n.look_updated }
    }

    fn same_for_user(&self, o: &Entry) -> bool {
        self.deleted == o.deleted && self.text == o.text && self.done == o.done && self.look.shared() == o.look.shared()
    }
}

pub fn valid_id(id: &str) -> bool {
    (1..=32).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Checks the downloaded file: only the valid entries are kept.
pub fn parse_doc(bytes: &[u8]) -> Notes {
    let doc: Value = serde_json::from_slice(bytes).unwrap_or_default();
    let mut out = Notes::new();
    let Some(notes) = doc.get("notes").and_then(Value::as_object) else { return out };
    for (id, e) in notes {
        let Some(entry) = parse_entry(e).filter(|_| valid_id(id)) else { continue };
        out.insert(id.clone(), entry);
    }
    out
}

pub fn parse_entry(e: &Value) -> Option<Entry> {
    let o = e.as_object()?;
    let updated = match o.get("updated") {
        None | Some(Value::Null) => 0.0,
        Some(v) => v.as_f64()?,
    };
    Some(if o.get("deleted").and_then(Value::as_bool).unwrap_or(false) {
        Entry::deleted(updated)
    } else {
        let text = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
        Entry {
            deleted: false,
            updated,
            text: text("text"),
            done: o.get("done").and_then(Value::as_bool).unwrap_or(false),
            by: text("by"),
            look: o.get("look").and_then(Value::as_object).map(Look::clean).unwrap_or_default(),
            look_updated: o.get("look_updated").and_then(Value::as_f64).unwrap_or(0.0),
        }
    })
}

pub fn build_doc(notes: &Notes, host: &str) -> Vec<u8> {
    json!({ "format": 1, "notes": notes, "saved_at": now(), "saved_on": host }).to_string().into_bytes()
}

/// Returns the new shared state and the entries to be taken over locally. When equal, the remote one wins.
pub fn merge(local: &Notes, remote: &Notes, now: f64) -> (Notes, Notes) {
    let cutoff = now - TOMBSTONE_SECS;
    let (mut out, mut to_local) = (Notes::new(), Notes::new());
    let ids: std::collections::BTreeSet<&String> = local.keys().chain(remote.keys()).collect();
    for id in ids {
        let (mine, theirs) = (local.get(id), remote.get(id));
        let win = match (mine, theirs) {
            (Some(m), Some(t)) => {
                let mut win = if m.updated > t.updated { m.clone() } else { t.clone() };
                if !m.deleted && !t.deleted {
                    let look = if m.look_updated > t.look_updated { m } else { t };
                    win.look = look.look.clone();
                    win.look_updated = look.look_updated;
                }
                win
            }
            (Some(e), None) | (None, Some(e)) => e.clone(),
            (None, None) => continue,
        };
        if win.deleted && win.updated < cutoff {
            continue;
        }
        if mine.is_none_or(|m| !m.same_for_user(&win)) {
            to_local.insert(id.clone(), win.clone());
        }
        out.insert(id.clone(), win);
    }
    (out, to_local)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemoteFile {
    pub id: String,
    pub version: Option<String>,
}

/// The cloud's operations; Google Drive in the app, a fake one in the tests.
#[allow(async_fn_in_trait)]
pub trait Drive {
    type Error;
    async fn list(&self) -> Result<Vec<RemoteFile>, Self::Error>;
    async fn download(&self, id: &str) -> Result<Vec<u8>, Self::Error>;
    /// Overwrites an existing file, or creates a new one for `None`.
    async fn upload(&self, id: Option<&str>, body: Vec<u8>) -> Result<RemoteFile, Self::Error>;
    async fn delete(&self, id: &str) -> Result<(), Self::Error>;
}

pub struct Outcome {
    /// Whether anything has changed, here or in the cloud.
    pub changed: bool,
    /// The windows of these notes have to be refreshed.
    pub refresh: Vec<String>,
}

/// One step of syncing. `dirty`: whether there is a local change not uploaded; on an error the caller sets it back.
pub async fn sync_once<D: Drive>(drive: &D, store: &Mutex<Store>, dirty: &AtomicBool, host: &str) -> Result<Outcome, D::Error> {
    let files = drive.list().await?;
    let unchanged = files.len() == 1 && files[0].version.is_some() && files[0].version.as_deref() == store.lock().remote_version();
    if unchanged && !dirty.load(Ordering::SeqCst) {
        return Ok(Outcome { changed: false, refresh: Vec::new() });
    }
    dirty.store(false, Ordering::SeqCst);
    // If two computers created the file at the same time, there may be several: we merge them.
    let mut remote = Notes::new();
    for f in &files {
        let doc = parse_doc(&drive.download(&f.id).await?);
        remote = if remote.is_empty() { doc } else { merge(&doc, &remote, now()).0 };
    }
    let (out, refresh, took) = {
        let mut st = store.lock();
        let (out, to_local) = merge(&st.sync_view(), &remote, now());
        let refresh = if to_local.is_empty() { Vec::new() } else { st.apply_remote(&to_local) };
        st.prune_deleted(now() - TOMBSTONE_SECS);
        (out, refresh, !to_local.is_empty())
    };
    let mut version = files.first().and_then(|f| f.version.clone());
    let upload = out != remote || files.len() != 1;
    if upload {
        let up = drive.upload(files.first().map(|f| f.id.as_str()), build_doc(&out, host)).await?;
        version = up.version;
        for f in files.iter().filter(|f| f.id != up.id) {
            let _ = drive.delete(&f.id).await;
        }
    }
    store.lock().set_remote_version(version);
    Ok(Outcome { changed: took || upload, refresh })
}

/// The same with the file of the extras. It goes before the notes: a type or a reminder may wait for its note, and what is
/// in the trash is up there before the note is gone.
pub async fn sync_extras<D: Drive>(drive: &D, store: &Mutex<Store>) -> Result<Outcome, D::Error> {
    let files = drive.list().await?;
    {
        let mut st = store.lock();
        let unchanged = files.len() == 1 && files[0].version.is_some() && files[0].version.as_deref() == st.extras_version();
        if unchanged && !st.extras_dirty() {
            return Ok(Outcome { changed: false, refresh: Vec::new() });
        }
        st.set_extras_dirty(false);
    }
    let r = exchange_extras(drive, store, &files).await;
    if r.is_err() {
        store.lock().set_extras_dirty(true);
    }
    r
}

async fn exchange_extras<D: Drive>(drive: &D, store: &Mutex<Store>, files: &[RemoteFile]) -> Result<Outcome, D::Error> {
    let mut remote = extras::Extras::new();
    for f in files {
        remote = extras::merge(&extras::parse(&drive.download(&f.id).await?), &remote);
    }
    let (out, refresh, took) = store.lock().merge_extras(&remote);
    let mut version = files.first().and_then(|f| f.version.clone());
    let upload = out != remote || files.len() > 1;
    if upload {
        let up = drive.upload(files.first().map(|f| f.id.as_str()), extras::build(&out)).await?;
        version = up.version;
        for f in files.iter().filter(|f| f.id != up.id) {
            let _ = drive.delete(&f.id).await;
        }
    }
    store.lock().set_extras_version(version);
    Ok(Outcome { changed: took || upload, refresh })
}
