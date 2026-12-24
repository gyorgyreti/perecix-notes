use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use parking_lot::Mutex;
use serde_json::{json, Value};

use crate::arrange::{arrange, MODES};
use crate::geometry::*;
use crate::legacy::{self, Live};
use crate::model::*;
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
        let r = window_rect(&n);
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
