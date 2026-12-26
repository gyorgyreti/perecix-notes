use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use parking_lot::Mutex;
use serde_json::{json, Value};

use crate::arrange::{arrange, MODES};
use crate::geometry::*;
use crate::legacy::{self, Live};
use crate::extras;
use crate::model::*;
use crate::remind::{parse_time, Remind};
use crate::resume::ResumeDetector;
use crate::store::{file_names, read_notes, Store};
use crate::sync::*;
use crate::now;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests-data/post-it-13")
}
fn p(v: Value) -> Patch {
    Patch::clean(&v)
}
fn tick() {
    std::thread::sleep(Duration::from_millis(3));
}
fn dir_state(d: &Path) -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<_> = std::fs::read_dir(d).unwrap().flatten().map(|f| (f.file_name().into_string().unwrap(), std::fs::read(f.path()).unwrap())).collect();
    v.sort();
    v
}

// --- taking over the old Post-it's data ---

#[test]
fn legacy_import_keeps_everything_and_leaves_old_files() {
    let before = dir_state(&fixture());
    let t = tempfile::tempdir().unwrap();
    let r = legacy::import(t.path(), &[fixture()], None).unwrap();
    assert!(r.failed.is_empty());
    assert_eq!(dir_state(&fixture()), before, "the old files must not change");

    let mut s = Store::open(t.path());
    assert_eq!(s.notes().iter().map(|n| n.text.as_str()).collect::<Vec<_>>(), ["helyi"]);
    s.use_account("Anna@Example.com");
    let old = read_notes(&fixture().join(file_names("anna@example.com").0)).unwrap();
    assert_eq!(s.notes(), old, "text, place, look, time stamp and author are all the same");
    assert_eq!(old.len(), 4);
    let first = &s.notes()[0];
    assert_eq!(first.text, "Tej, kenyér\nárvíztűrő tükörfúrógép 🙂");
    assert_eq!((first.x, first.y, first.w, first.h, first.rotation), (Some(1686), Some(633), 220, 165, 0.9));
    assert_eq!(s.notes()[1].x, Some(-1500));
    assert!(s.remote_version().is_none(), "the first sync downloads in any case");
    assert_eq!(s.sync_view().values().filter(|e| e.deleted).count(), 1, "the trace of the deletion came over too");
    s.use_account("bela@example.com");
    assert_eq!(s.notes()[0].text, "Béla cetlije");
}

#[test]
fn legacy_import_merges_sources_by_freshness() {
    let (a, b, t) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let w = |d: &Path, f: &str, v: Value| std::fs::write(d.join(f), v.to_string()).unwrap();
    w(a.path(), "notes.json", json!([{"id":"1","text":"old","updated":10,"x":1,"y":1},{"id":"2","text":"deleted","updated":10}]));
    w(b.path(), "notes.json", json!([{"id":"1","text":"new","updated":20,"x":9,"y":9},{"id":"3","text":"only here","updated":5}]));
    w(b.path(), "sync.json", json!({"machine":"m","version":"7","deleted":{"2":15.5}}));
    std::fs::write(b.path().join("notes-0123456789ab.json"), "{damaged").unwrap();
    let live = Live { account: String::new(), notes: vec![Note { id: "4".into(), text: "running".into(), updated: 1.0, ..Note::default() }] };
    let r = legacy::import(t.path(), &[a.path().into(), b.path().into()], Some(live)).unwrap();
    assert_eq!(r.failed.len(), 1, "it reports the damaged file and takes over the rest");
    let s = Store::open(t.path());
    let mut texts: Vec<_> = s.notes().iter().map(|n| n.text.as_str()).collect();
    texts.sort();
    assert_eq!(texts, ["new", "only here", "running"]);
    assert_eq!(s.get("1").unwrap().x, Some(1), "the place is the first source's");
    // Run a second time, it stays the same.
    legacy::import(t.path(), &[a.path().into(), b.path().into()], None).unwrap();
    assert_eq!(Store::open(t.path()).notes().len(), 3);
}

#[test]
fn legacy_autostart_command() {
    let d = |s: &str| legacy::source_dir_from_command(s);
    assert_eq!(d(r#""C:\Py\pythonw.exe" "C:\Temp\postit x\postit_server.py" --no-browser"#), Some(PathBuf::from(r"C:\Temp\postit x")));
    assert_eq!(d(r#""C:\Users\a\AppData\Local\Programs\Post-it\Post-it.exe" --no-browser"#), None);
}

// --- storage ---

#[test]
fn first_login_adopts_local_notes_and_accounts_stay_separate() {
    let t = tempfile::tempdir().unwrap();
    let mut s = Store::open(t.path());
    let id = s.create(&p(json!({"text":"local"}))).id;
    assert!(s.use_account("a@example.com").is_empty(), "the same notes stay");
    assert!(s.get(&id).is_some());
    s.use_account("");
    assert!(s.notes().is_empty(), "no copy stays in the local set");
    s.use_account("b@example.com");
    assert!(s.notes().is_empty(), "the second account does not get the first one's notes");
    s.use_account("a@example.com");
    assert_eq!(Store::open(t.path()).notes().len(), 0);
    assert!(s.get(&id).is_some());
}

#[test]
fn damaged_file_is_kept_aside_and_backup_is_used() {
    let t = tempfile::tempdir().unwrap();
    Store::open(t.path()).create(&p(json!({"text":"important"})));
    Store::open(t.path()); // the backup copy is made
    std::fs::write(t.path().join("notes.json"), "[{\"id\"").unwrap();
    let s = Store::open(t.path());
    assert_eq!(s.notes()[0].text, "important");
    assert!(std::fs::read_dir(t.path()).unwrap().flatten().any(|f| f.file_name().to_string_lossy().contains("damaged")));
}

#[test]
fn update_marks_only_what_changed() {
    let t = tempfile::tempdir().unwrap();
    let mut s = Store::open(t.path());
    let n = s.create(&p(json!({"x":1,"y":2})));
    tick();
    assert_eq!(s.update(&n.id, &Patch::position(5, 6)), crate::store::Change { any: true, synced: false }, "the place is not synced");
    assert_eq!(s.get(&n.id).unwrap().updated, n.updated);
    assert!(s.update(&n.id, &p(json!({"color":"#C2F5B5"}))).synced);
    let m = s.get(&n.id).unwrap().clone();
    assert!(m.look_updated > 0.0 && m.updated == n.updated && m.color == "#c2f5b5");
    assert!(!s.update(&n.id, &p(json!({"color":"#c2f5b5"}))).any);
    assert!(!s.update("nincs", &p(json!({"text":"x"}))).any);
}

#[test]
fn values_are_cleaned() {
    let l = p(json!({"w":1,"h":99999,"rotation":350,"opacity":0,"font_size":100,"color":"red","x":null,"text":5})).look;
    assert_eq!((l.w, l.h, l.rotation, l.opacity, l.font_size), (Some(150), Some(2000), Some(-10.0), Some(0.2), Some(48)));
    assert!(l.color.is_none() && l.x.is_none());
}

// --- syncing: two simulated computers, a shared fake Drive ---

#[derive(Default)]
struct FakeDrive {
    files: Mutex<Vec<(String, u64, Vec<u8>)>>,
    n: AtomicUsize,
    uploads: AtomicUsize,
    downloads: AtomicUsize,
    fail_upload: AtomicBool,
}

impl Drive for &FakeDrive {
    type Error = String;
    async fn list(&self) -> Result<Vec<RemoteFile>, String> {
        Ok(self.files.lock().iter().map(|(id, v, _)| RemoteFile { id: id.clone(), version: Some(v.to_string()) }).collect())
    }
    async fn download(&self, id: &str) -> Result<Vec<u8>, String> {
        self.downloads.fetch_add(1, Ordering::SeqCst);
        Ok(self.files.lock().iter().find(|f| f.0 == id).unwrap().2.clone())
    }
    async fn upload(&self, id: Option<&str>, body: Vec<u8>) -> Result<RemoteFile, String> {
        if self.fail_upload.load(Ordering::SeqCst) {
            return Err("no network".into());
        }
        self.uploads.fetch_add(1, Ordering::SeqCst);
        let mut files = self.files.lock();
        if let Some(f) = files.iter_mut().find(|f| Some(f.0.as_str()) == id) {
            f.1 += 1;
            f.2 = body;
            return Ok(RemoteFile { id: f.0.clone(), version: Some(f.1.to_string()) });
        }
        let id = format!("f{}", self.n.fetch_add(1, Ordering::SeqCst));
        files.push((id.clone(), 1, body));
        Ok(RemoteFile { id, version: Some("1".into()) })
    }
    async fn delete(&self, id: &str) -> Result<(), String> {
        self.files.lock().retain(|f| f.0 != id);
        Ok(())
    }
}

struct Pc {
    _dir: tempfile::TempDir,
    store: Mutex<Store>,
    dirty: AtomicBool,
}

impl Pc {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path());
        s.author = "en@example.com".into();
        s.use_account("en@example.com");
        Self { store: Mutex::new(s), dirty: AtomicBool::new(true), _dir: dir }
    }
    fn sync(&self, d: &FakeDrive) -> Outcome {
        futures::executor::block_on(sync_once(&d, &self.store, &self.dirty, "pc")).unwrap()
    }
    /// A round of this version: the extras, then the notes. The older ones do only the second half, and it is the same as ours.
    fn sync_all(&self, d: &FakeDrive, x: &FakeDrive) {
        futures::executor::block_on(sync_extras(&x, &self.store)).unwrap();
        self.sync(d);
    }
    fn create(&self, v: Value) -> String {
        self.dirty.store(true, Ordering::SeqCst);
        self.store.lock().create(&p(v)).id
    }
    fn update(&self, id: &str, v: Value) {
        tick();
        if self.store.lock().update(id, &p(v)).synced {
            self.dirty.store(true, Ordering::SeqCst);
        }
    }
    fn delete(&self, id: &str) {
        tick();
        self.store.lock().delete(id);
        self.dirty.store(true, Ordering::SeqCst);
    }
    fn get(&self, id: &str) -> Option<Note> {
        self.store.lock().get(id).cloned()
    }
}

#[test]
fn two_machines_sync() {
    let d = FakeDrive::default();
    let (a, b) = (Pc::new(), Pc::new());
    let id = a.create(json!({"text":"Tej","color":"#ffb8d9","w":300,"x":11,"y":12}));
    a.sync(&d);
    assert_eq!(b.sync(&d).refresh, [id.clone()]);
    let n = b.get(&id).unwrap();
    assert_eq!((n.text.as_str(), n.color.as_str(), n.w, n.x, n.by.as_str()), ("Tej", "#ffb8d9", 300, Some(11), "en@example.com"));

    // The place is separate on each computer, the rest of the look is shared.
    let ups = d.uploads.load(Ordering::SeqCst);
    b.update(&id, json!({"x":5}));
    b.sync(&d);
    assert_eq!(d.uploads.load(Ordering::SeqCst), ups);
    b.update(&id, json!({"color":"#b3dcff","x":9}));
    b.sync(&d);
    a.sync(&d);
    let n = a.get(&id).unwrap();
    assert_eq!((n.color.as_str(), n.x), ("#b3dcff", Some(11)));

    // Writing text and rotating at the same time: both are kept.
    a.update(&id, json!({"text":"Tej!"}));
    b.update(&id, json!({"rotation":3.5}));
    a.sync(&d);
    b.sync(&d);
    a.sync(&d);
    for n in [a.get(&id).unwrap(), b.get(&id).unwrap()] {
        assert_eq!((n.text.as_str(), n.rotation), ("Tej!", 3.5));
    }

    // In a conflict the later one wins.
    a.update(&id, json!({"text":"A"}));
    b.update(&id, json!({"text":"B later"}));
    a.sync(&d);
    b.sync(&d);
    a.sync(&d);
    assert_eq!(a.get(&id).unwrap().text, "B later");

    // Done, then undone.
    b.update(&id, json!({"done":true,"visible":false}));
    b.sync(&d);
    a.sync(&d);
    assert!(a.get(&id).is_some_and(|n| n.done && !n.visible));
    a.update(&id, json!({"done":false,"visible":true}));
    a.sync(&d);
    b.sync(&d);
    assert!(b.get(&id).is_some_and(|n| !n.done && n.visible));

    // No traffic when idle.
    a.sync(&d);
    b.sync(&d);
    let (u, dl) = (d.uploads.load(Ordering::SeqCst), d.downloads.load(Ordering::SeqCst));
    for _ in 0..3 {
        assert!(!a.sync(&d).changed && !b.sync(&d).changed);
    }
    assert_eq!((u, dl), (d.uploads.load(Ordering::SeqCst), d.downloads.load(Ordering::SeqCst)));

    // A deletion goes over and does not come back; an edit later than the deletion wins, though.
    a.delete(&id);
    a.sync(&d);
    b.sync(&d);
    a.sync(&d);
    assert!(a.get(&id).is_none() && b.get(&id).is_none());
    let v = a.create(json!({"text":"dispute"}));
    a.sync(&d);
    b.sync(&d);
    a.delete(&v);
    b.update(&v, json!({"text":"dispute, edited"}));
    a.sync(&d);
    b.sync(&d);
    a.sync(&d);
    assert_eq!(a.get(&v).unwrap().text, "dispute, edited");
}

#[test]
fn duplicate_remote_files_are_merged() {
    let d = FakeDrive::default();
    let (a, b) = (Pc::new(), Pc::new());
    let (x, y) = (a.create(json!({"text":"a"})), b.create(json!({"text":"b"})));
    for pc in [&a, &b] {
        let body = build_doc(&pc.store.lock().sync_view(), "pc");
        futures::executor::block_on((&d).upload(None, body)).unwrap();
    }
    a.sync(&d);
    b.sync(&d);
    assert_eq!(d.files.lock().len(), 1);
    assert!(a.get(&y).is_some() && b.get(&x).is_some());
}

#[test]
fn old_program_document_round_trip() {
    let raw = std::fs::read(fixture().join("postit.json")).unwrap();
    let doc = parse_doc(&raw);
    assert_eq!(doc.len(), 5);
    let old: Value = serde_json::from_slice(&raw).unwrap();
    let new: Value = serde_json::from_slice(&build_doc(&doc, "pc")).unwrap();
    assert_eq!(new["format"], 1);
    for (id, e) in old["notes"].as_object().unwrap() {
        assert_eq!(&new["notes"][id], e, "the old program reads back the same");
    }
}

#[test]
fn invalid_remote_entries_and_old_tombstones() {
    let doc = parse_doc(r#"{"notes":{"zz":{"text":"x"},"abc":"wrong","def":{"updated":"x"},"0a":{"text":"good é","updated":5}}}"#.as_bytes());
    assert_eq!(doc.keys().collect::<Vec<_>>(), ["0a"]);
    assert!(parse_doc(b"<html>").is_empty());
    let old = Notes::from([("aa".to_string(), Entry::deleted(now() - 100.0 * 86400.0))]);
    assert!(merge(&Notes::new(), &old, now()).0.is_empty());
}

// --- what the older versions don't know ---

#[test]
fn extras_get_over_and_an_older_version_does_no_harm() {
    let (d, x) = (FakeDrive::default(), FakeDrive::default());
    let (a, b, old) = (Pc::new(), Pc::new(), Pc::new());
    let id = a.create(json!({"text":"Shopping\n☐ Milk","kind":"list"}));
    let everybody = || {
        for _ in 0..2 {
            a.sync_all(&d, &x);
            old.sync(&d);
            b.sync_all(&d, &x);
        }
    };
    everybody();
    assert_eq!(b.get(&id).unwrap().kind, LIST);
    assert_eq!((old.get(&id).unwrap().kind.as_str(), old.get(&id).unwrap().text.as_str()), ("", "Shopping\n☐ Milk"));

    // The older one writes the whole file again: the type, the reminder and the folding stay.
    b.update(&id, json!({"folded":true,"remind":{"at":"2999-01-04T19:00","repeat":{"unit":"week"}}}));
    old.update(&id, json!({"text":"Shopping\n☑ Milk\nBread","color":"#b3dcff"}));
    everybody();
    for n in [a.get(&id).unwrap(), b.get(&id).unwrap()] {
        assert_eq!((n.kind.as_str(), n.folded, n.text.as_str(), n.color.as_str()), (LIST, true, "Shopping\n☑ Milk\nBread", "#b3dcff"));
        assert_eq!(n.remind.unwrap().repeat.unwrap().from, "2999-01-04T19:00");
    }

    // Each field on its own: two changes at the same time are both kept.
    a.update(&id, json!({"folded":false}));
    b.update(&id, json!({"remind":null}));
    everybody();
    for n in [a.get(&id).unwrap(), b.get(&id).unwrap()] {
        assert!(!n.folded && n.remind.is_none() && n.kind == LIST);
    }

    // Into the trash: the older one sees that it is gone, the others can bring it back.
    a.delete(&id);
    everybody();
    assert!(old.get(&id).is_none() && b.get(&id).is_none());
    assert_eq!(b.store.lock().trash()[0].note.text, "Shopping\n☑ Milk\nBread");
    tick();
    assert!(b.store.lock().restore(&id));
    b.dirty.store(true, Ordering::SeqCst);
    everybody();
    for n in [a.get(&id).unwrap(), b.get(&id).unwrap(), old.get(&id).unwrap()] {
        assert_eq!((n.text.as_str(), n.color.as_str()), ("Shopping\n☑ Milk\nBread", "#b3dcff"));
    }
    assert!(a.get(&id).unwrap().kind == LIST && a.store.lock().trash().is_empty());

    // Edited on the older one after it was deleted here: it lives, and is not in the trash too.
    a.delete(&id);
    old.update(&id, json!({"text":"Still needed"}));
    everybody();
    assert!(a.get(&id).unwrap().text == "Still needed" && a.store.lock().trash().is_empty());

    // For good, everywhere.
    a.delete(&id);
    everybody();
    tick();
    b.store.lock().purge(&[id.clone()]);
    everybody();
    assert!(a.store.lock().trash().is_empty() && !String::from_utf8_lossy(&x.files.lock()[0].2).contains("Still needed"));

    // No traffic when idle.
    let n = || [&d, &x].map(|d| (d.uploads.load(Ordering::SeqCst), d.downloads.load(Ordering::SeqCst)));
    let before = n();
    a.sync_all(&d, &x);
    b.sync_all(&d, &x);
    assert_eq!(n(), before);
}

#[test]
fn an_older_version_in_the_same_folder_does_no_harm() {
    let t = tempfile::tempdir().unwrap();
    let mut s = Store::open(t.path());
    let id = s.create(&p(json!({"text":"Call","kind":"time","remind":{"at":"2999-01-01T09:00"}}))).id;
    let gone = s.create(&p(json!({"text":"Old"}))).id;
    s.delete(&gone);
    let file = t.path().join("notes.json");
    let mut raw: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert!(raw[0].get("kind").is_none() && raw[0].get("remind").is_none(), "the older one's file is as it was");
    raw[0]["text"] = json!("Call her");
    std::fs::write(&file, raw.to_string()).unwrap();
    let s = Store::open(t.path());
    let n = s.get(&id).unwrap();
    assert_eq!((n.text.as_str(), n.kind.as_str(), n.remind.as_ref().unwrap().at.as_str()), ("Call her", TIME, "2999-01-01T09:00"));
    assert_eq!(s.trash()[0].note.text, "Old");
}

#[test]
fn a_failed_upload_of_the_extras_is_tried_again() {
    let (d, x) = (FakeDrive::default(), FakeDrive::default());
    let (a, b) = (Pc::new(), Pc::new());
    let id = a.create(json!({"text":"x","kind":"list"}));
    x.fail_upload.store(true, Ordering::SeqCst);
    assert!(futures::executor::block_on(sync_extras(&&x, &a.store)).is_err());
    x.fail_upload.store(false, Ordering::SeqCst);
    a.sync_all(&d, &x);
    b.sync_all(&d, &x);
    assert_eq!(b.get(&id).unwrap().kind, LIST);
}

#[test]
fn unknown_fields_are_kept_and_the_trash_empties_itself() {
    let doc = json!({"format":2,"notes":{
        "aa":{"kind":{"v":"list","t":now()},"later":{"v":[1],"t":5}},
        "bb":{"trash":{"v":{"text":"old","updated":1},"t":now() - 31.0 * 86400.0},"kind":{"v":"list","t":now()}},
        "cc":{"kind":{"v":"list","t":now() - 91.0 * 86400.0}},
        "dd":{"kind":{"v":"list","t":1}}, "zz":{"kind":{"v":"list","t":1}}, "ee":"wrong"}});
    let mut x = extras::parse(doc.to_string().as_bytes());
    extras::prune(&mut x, &["dd"].into(), now());
    assert_eq!(x.keys().collect::<Vec<_>>(), ["aa", "bb", "dd"]);
    assert_eq!(x["aa"]["later"].v, json!([1]));
    assert!(x["bb"].len() == 1 && x["bb"]["trash"].v.is_null());
    assert_eq!(extras::parse(&extras::build(&x)), x);
}

#[test]
fn an_empty_note_is_not_put_in_the_trash() {
    let t = tempfile::tempdir().unwrap();
    let mut s = Store::open(t.path());
    let id = s.create(&p(json!({"text":" "}))).id;
    assert!(s.delete(&id) && s.trash().is_empty());
}

// --- reminders ---

#[test]
fn repeated_reminders() {
    let next = |at: &str, repeat: Value, now: &str| Remind::clean(&json!({"at":at,"repeat":repeat})).unwrap().next(parse_time(now).unwrap()).map(|r| r.at);
    let is = |s: &str| Some(s.to_string());
    assert_eq!(next("2026-12-28T09:00", Value::Null, "2026-12-28T09:00"), None);
    assert_eq!(next("2026-12-28T09:00", json!({"unit":"day"}), "2026-12-28T09:00"), is("2026-12-29T09:00"));
    assert_eq!(next("2026-12-28T09:00", json!({"unit":"day","every":3}), "2027-01-01T08:00"), is("2027-01-03T09:00"));
    assert_eq!(next("2026-12-28T09:00", json!({"unit":"day"}), "2027-01-05T08:59"), is("2027-01-05T09:00"), "the ones missed are not made up for");
    assert_eq!(next("2027-01-01T09:00", json!({"unit":"weekday"}), "2027-01-01T09:05"), is("2027-01-04T09:00"), "Friday, then Monday");
    assert_eq!(next("2026-12-28T19:00", json!({"unit":"week","every":2}), "2026-12-28T19:01"), is("2027-01-11T19:00"));
    assert_eq!(next("2027-01-31T08:00", json!({"unit":"month"}), "2027-01-31T08:00"), is("2027-02-28T08:00"));
    assert_eq!(next("2027-02-28T08:00", json!({"unit":"month","from":"2027-01-31T08:00"}), "2027-02-28T08:00"), is("2027-03-31T08:00"));
    assert_eq!(next("2028-02-29T08:00", json!({"unit":"year"}), "2028-02-29T08:00"), is("2029-02-28T08:00"));
    assert!(Remind::clean(&json!({"at":"tomorrow"})).is_none() && Remind::clean(&json!({"at":"2026-02-30T09:00"})).is_none());
    assert!(Remind::clean(&json!({"at":"2026-12-28T09:00","repeat":{"unit":"hour"}})).unwrap().repeat.is_none());
}

#[test]
fn a_reminder_speaks_until_it_is_answered() {
    let t = tempfile::tempdir().unwrap();
    let mut s = Store::open(t.path());
    let at = |s: &str| parse_time(s).unwrap();
    let id = s.create(&p(json!({"text":"Bins","kind":"time","folded":true,"remind":{"at":"2999-01-01T19:00","repeat":{"unit":"week"}}}))).id;
    assert!(s.tick(at("2999-01-01T18:59")).is_empty() && s.get(&id).unwrap().is_flat());
    assert_eq!(s.tick(at("2999-01-01T19:00")), [id.clone()]);
    assert!(s.tick(at("2999-01-01T19:01")).is_empty(), "it is told once");
    assert!(s.get(&id).unwrap().due && !s.get(&id).unwrap().is_flat());

    // "Later": it is silent until then, and the repetition does not move.
    s.update(&id, &p(json!({"remind":{"at":"2020-01-06T19:00","repeat":{"unit":"week","from":"2020-01-06T19:00"},"later":"2999-01-01T20:00"}})));
    assert!(!s.get(&id).unwrap().due);
    s.update(&id, &p(json!({"remind":{"at":"2020-01-06T19:00","repeat":{"unit":"week","from":"2020-01-06T19:00"}}})));
    assert!(s.get(&id).unwrap().due);
    assert!(s.finish(&id).synced);
    let n = s.get(&id).unwrap();
    let r = n.remind.clone().unwrap();
    assert!(!n.done && !n.due && r.later.is_none() && r.at.ends_with("T19:00") && parse_time(&r.at).unwrap() > crate::remind::local_now());
    // Not being reminded of it, the ✓ is the end of all of it.
    s.finish(&id);
    assert!(s.get(&id).unwrap().done);

    let once = s.create(&p(json!({"text":"Once","remind":{"at":"2020-01-01T09:00"}}))).id;
    assert!(s.get(&once).unwrap().due);
    s.finish(&once);
    let n = s.get(&once).unwrap();
    assert!(n.done && !n.visible && !n.due);
    s.update(&once, &p(json!({"done":false,"visible":true})));
    let n = s.get(&once).unwrap();
    assert!(n.remind.is_none() && !n.due, "brought back, it does not speak at once");
}

// --- geometria ---

fn screens() -> Vec<Screen> {
    let s = |x: f64, y: f64, w: f64, h: f64, scale: f64| Screen { full: Rect::new(x, y, w, h), work: Rect::new(x, y, w, h - 40.0 * scale), scale, points: false };
    vec![s(0.0, 0.0, 1920.0, 1080.0, 1.0), s(1920.0, 0.0, 3840.0, 2160.0, 2.0), s(-1280.0, 0.0, 1280.0, 1024.0, 1.0)]
}

#[test]
fn coordinates_round_trip_on_mixed_scale() {
    let s = screens();
    assert_eq!(s[1].to_physical(2020.0, 100.0), (2120.0, 200.0));
    for sc in &s {
        let (x, y) = sc.to_logical(sc.full.x + 100.0, 50.0);
        assert_eq!(sc.to_physical(x, y), (sc.full.x + 100.0, 50.0));
    }
    assert_eq!(screen_at(&s, 2020.0, 100.0).unwrap().scale, 2.0);
    assert_eq!(screen_at(&s, -5000.0, 100.0).unwrap().full.x, -1280.0);
    let mac = Screen { points: true, ..s[1] };
    assert_eq!(mac.to_logical(3840.0, 100.0), (1920.0, 50.0));
}

#[test]
fn window_and_note_position_round_trip() {
    for rotation in [0.0, 2.5, -45.0, 90.0, 170.0] {
        let n = Note { x: Some(-300), y: Some(77), w: 251, h: 180, rotation, ..Note::default() };
        let r = window_rect(&n, None);
        assert_eq!(note_pos(&n, r.x, r.y), (-300, 77));
        let (x, y) = resize_keep_corner(&n, 400, 300);
        let m = Note { x: Some(x), y: Some(y), w: 400, h: 300, ..n.clone() };
        let corner = |n: &Note| {
            let (cx, cy) = center(n);
            let (dx, dy) = rotate(-n.w as f64 / 2.0, -n.h as f64 / 2.0, n.rotation);
            (cx + dx, cy + dy)
        };
        let (a, b) = (corner(&n), corner(&m));
        assert!((a.0 - b.0).abs() < 1.0 && (a.1 - b.1).abs() < 1.0);
    }
}

#[test]
fn hit_only_on_paper() {
    let n = Note { x: Some(100), y: Some(100), w: 200, h: 200, rotation: 45.0, ..Note::default() };
    assert!(hit(&n, 200.0, 200.0));
    assert!(!hit(&n, 105.0, 105.0), "the empty corner next to the rotated paper lets it through");
    assert!(hit(&n, 200.0, 70.0), "the corner that sticks out belongs to the paper");
    let flat = Note { rotation: 0.0, ..n };
    assert!(hit(&flat, 305.0, 305.0) && !hit(&flat, 305.0, 200.0) && !hit(&flat, 95.0, 200.0));
}

#[test]
fn folding_keeps_the_header_in_its_place() {
    for rotation in [0.0, 4.0, -30.0, 90.0] {
        let whole = Note { x: Some(100), y: Some(200), w: 260, h: 240, rotation, ..Note::default() };
        let flat = Note { folded: true, ..whole.clone() };
        let top = |n: &Note| {
            let ((cx, cy), (dx, dy)) = (center(n), rotate(0.0, -n.height() as f64 / 2.0, n.rotation));
            (cx + dx, cy + dy)
        };
        let (a, b) = (top(&whole), top(&flat));
        assert!((a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01);
        let r = window_rect(&flat, None);
        assert_eq!(note_pos(&flat, r.x, r.y), (100, 200), "unfolded, it is where it was");
        assert!(hit(&flat, center(&flat).0, center(&flat).1) && !hit(&flat, center(&whole).0, center(&whole).1));
    }
}

#[test]
fn the_editing_bar_has_a_place_on_the_screen() {
    let area = Rect::new(0.0, 0.0, 1280.0, 984.0);
    let at = |x, y| Note { x: Some(x), y: Some(y), w: 260, h: 240, ..Note::default() };
    for (n, below) in [(at(500, 400), false), (at(500, 20), true), (at(0, 400), false), (at(1100, 700), false)] {
        let b = Bar::beside(&n, area, 500.0, 140.0, 70.0);
        let (cx, cy) = center(&n);
        let (x, y) = (cx + b.x, cy + b.y);
        assert!(b.below == below && x >= 0.0 && x + 500.0 <= 1280.0 && y >= 0.0 && y + 140.0 <= 984.0, "{b:?}");
        let r = window_rect(&n, Some(&b));
        assert!(r.contains(x, y) && r.contains(x + 500.0, y + 140.0));
        assert_eq!((r.x + r.w / 2.0, r.y + r.h / 2.0), (cx, cy), "the paper stays in the middle");
        let (near, far) = if below { (y + 5.0, y + 135.0) } else { (y + 135.0, y + 5.0) };
        assert!(b.hit(&n, x + 250.0, near) && !b.hit(&n, x + 250.0, far), "only what is seen of it can be clicked");
    }
}

#[test]
fn a_formatted_text_gets_over_and_an_older_version_keeps_it() {
    let (d, x) = (FakeDrive::default(), FakeDrive::default());
    let (a, b, old) = (Pc::new(), Pc::new(), Pc::new());
    let rich = |s: &str| json!({"doc":{"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":s}]}]},"text":s});
    let id = a.create(json!({"text":"Party","kind":"rich","rich":rich("Party")}));
    let everybody = || {
        for _ in 0..2 {
            a.sync_all(&d, &x);
            old.sync(&d);
            b.sync_all(&d, &x);
        }
    };
    everybody();
    assert_eq!(b.get(&id).unwrap().rich, Some(rich("Party")));
    assert!(old.get(&id).unwrap().rich.is_none());
    // What the older one writes is seen by the text next to the formatted one.
    old.update(&id, json!({"text":"Party on Saturday"}));
    everybody();
    let n = b.get(&id).unwrap();
    assert_eq!((n.text.as_str(), n.rich.unwrap()["text"].as_str()), ("Party on Saturday", Some("Party")));

    b.update(&id, json!({"text":"Secret","rich":rich("Secret")}));
    everybody();
    let mut s = a.store.lock();
    assert!(s.delete(&id) && s.trash()[0].note.rich == Some(rich("Secret")));
    s.purge(&[id]);
    drop(s);
    everybody();
    assert!(!x.files.lock().iter().any(|f| String::from_utf8_lossy(&f.2).contains("Secret")), "deleted for good, nothing is left of it");
    assert!(clean_rich(&json!({"doc":"x","text":""})).is_none() && clean_rich(&json!({"doc":{}})).is_none());
    assert!(is_link("https://perecix.hu") && is_link("mailto:info@perecix.hu") && !is_link("file:///C:/x.exe") && !is_link("javascript:1") && !is_link("https://"));
}

#[test]
fn off_screen_notes_are_found() {
    let s = screens();
    let n = |x, y| Note { x: Some(x), y: Some(y), ..Note::default() };
    assert!(reachable(&n(100, 100), &s) && reachable(&n(-1200, 10), &s));
    assert!(!reachable(&n(9000, 100), &s) && !reachable(&n(100, 1060), &s), "it can't be grabbed behind the taskbar");
}

#[test]
fn arrange_keeps_notes_on_screen() {
    let area = Rect::new(-1280.0, 0.0, 1280.0, 984.0);
    let notes: Vec<Note> = (0..9).map(|i| Note { id: i.to_string(), color: PALETTE[i % 6].into(), visible: i != 3, done: i == 4, ..Note::default() }).collect();
    for mode in MODES {
        let out = arrange(mode, &notes, area);
        assert_eq!(out.len(), 7, "{mode}: the hidden and the done ones stay");
        for (_, q) in out.iter().filter(|_| mode != "straighten") {
            let (x, y) = (q.look.x.unwrap() as f64, q.look.y.unwrap() as f64);
            assert!(x >= area.x && x + 260.0 <= area.right() + 1.0 && y >= area.y && y < area.bottom(), "{mode} {x} {y}");
        }
    }
    assert!(arrange("unknown", &notes, area).is_empty());
}

#[test]
fn resume_detection() {
    let mut r = ResumeDetector::new(0.0, false);
    assert!(!r.step(3.0, false) && !r.step(6.0, true) && !r.step(9.0, true));
    assert!(r.step(12.0, false), "unlock");
    assert!(r.step(600.0, false), "waking up");
    assert!(!r.step(1200.0, true) && r.step(1203.0, false), "waking up locked, then unlock");
}
