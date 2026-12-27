//! The windows: one for each note, and the main window. A single thread handles the note windows, in order, so quick
//! changes one after the other do not get mixed up.

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

use notes_core::geometry::{self, Bar, Screen};
use notes_core::resume::ResumeDetector;
use notes_core::{now, Look, Note, Patch};
use parking_lot::Mutex;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use crate::native;
use crate::state::{self, AppState};

pub const MAIN: &str = "main";
/// In click-through mode the note becomes transparent in a circle this large around the mouse.
const HOLE_RADIUS: f64 = 400.0;

pub enum Job {
    /// Creates, refreshes or closes a note's window by the stored state.
    Refresh(String),
    RefreshAll,
    /// The note's interface has loaded, it can be shown.
    Ready(String),
    /// Brings it forward and starts editing.
    Edit(String),
}

struct Win {
    /// The note with its window's current place and size (without the text).
    geom: Note,
    ready: bool,
    shown: bool,
    topmost: Option<bool>,
    through: bool,
    hole: bool,
    edit: bool,
    drag: Option<Instant>,
    /// It should be seen, but was not at the last look.
    #[cfg_attr(not(windows), allow(dead_code))]
    missing: bool,
    /// The place of the editing bar of a complex note.
    bar: Option<Bar>,
    /// The starting state while resizing or rotating.
    start: Option<Note>,
}

pub struct Windows {
    tx: Sender<Job>,
    map: Mutex<HashMap<String, Win>>,
    screens: Mutex<Vec<Screen>>,
}

#[derive(Clone, Serialize)]
struct Hole {
    x: f64,
    y: f64,
    r: f64,
}

fn label(id: &str) -> String {
    format!("note-{id}")
}

pub fn window(app: &AppHandle, id: &str) -> Option<WebviewWindow> {
    app.get_webview_window(&label(id))
}

impl Windows {
    pub fn new() -> (Self, Receiver<Job>) {
        let (tx, rx) = channel();
        (Self { tx, map: Mutex::default(), screens: Mutex::default() }, rx)
    }

    pub fn send(&self, job: Job) {
        let _ = self.tx.send(job);
    }

    pub fn screens(&self, app: &AppHandle) -> Vec<Screen> {
        let cached = self.screens.lock().clone();
        if !cached.is_empty() {
            return cached;
        }
        let s = native::screens(app);
        *self.screens.lock() = s.clone();
        s
    }
}

pub fn spawn(app: AppHandle, rx: Receiver<Job>) {
    let a = app.clone();
    std::thread::spawn(move || {
        for job in rx {
            match job {
                Job::Refresh(id) => refresh(&a, &id),
                Job::RefreshAll => {
                    let st = a.state::<AppState>();
                    let mut ids = st.store.lock().ids();
                    ids.extend(st.windows.map.lock().keys().filter(|k| !ids.contains(k)).cloned().collect::<Vec<_>>());
                    ids.iter().for_each(|id| refresh(&a, id));
                }
                Job::Ready(id) => {
                    if let Some(w) = a.state::<AppState>().windows.map.lock().get_mut(&id) {
                        w.ready = true;
                    }
                    refresh(&a, &id);
                }
                Job::Edit(id) => {
                    if let Some(w) = a.state::<AppState>().windows.map.lock().get_mut(&id) {
                        w.edit = true;
                    }
                    refresh(&a, &id);
                }
            }
        }
    });
    let a = app.clone();
    std::thread::spawn(move || watch_mouse(&a));
    std::thread::spawn(move || watch_session(&app));
}

fn place(app: &AppHandle, w: &WebviewWindow, n: &Note) {
    let st = app.state::<AppState>();
    let screens = st.windows.screens(app);
    let (cx, cy) = geometry::center(n);
    if let Some(s) = geometry::screen_at(&screens, cx, cy) {
        let bar = st.windows.map.lock().get(&n.id).and_then(|w| w.bar);
        native::set_bounds(w, geometry::window_rect(n, bar.as_ref()), s);
    }
}

fn same_place(a: &Note, b: &Note) -> bool {
    (a.x, a.y, a.w, a.h, a.rotation, a.folded, a.due) == (b.x, b.y, b.w, b.h, b.rotation, b.folded, b.due)
}

fn refresh(app: &AppHandle, id: &str) {
    let st = app.state::<AppState>();
    let note = st.store.lock().get(id).filter(|n| n.visible || n.due).cloned();
    let Some(mut note) = note else {
        st.windows.map.lock().remove(id);
        if let Some(w) = window(app, id) {
            let _ = w.destroy();
        }
        return;
    };
    // One whose reminder speaks is seen even if it is hidden, alone or with the others, and it is above every window.
    let hidden = st.hidden_all.load(Ordering::SeqCst) && !note.due;
    let on_top = note.topmost || note.due;

    // The name of a window just closed may still be taken: we wait until it is gone.
    for _ in 0..40 {
        if window(app, id).is_none() || st.windows.map.lock().contains_key(id) {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }

    if note.x.is_none() || note.y.is_none() || window(app, id).is_none() {
        // A new note, or one appearing again: if it has no place or would not be visible, it gets one on the main screen.
        let screens = st.windows.screens(app);
        if let Some(main) = screens.first() {
            let index = st.store.lock().ids().iter().position(|i| i == id).unwrap_or(0);
            let area = main.logical_work();
            let pos = if note.x.is_none() || note.y.is_none() {
                Some(geometry::first_place(area, note.w, index))
            } else if !geometry::reachable(&note, &screens) {
                Some(geometry::centered(area, &note, index))
            } else {
                None
            };
            if let Some((x, y)) = pos {
                (note.x, note.y) = (Some(x), Some(y));
                st.store.lock().update(id, &Patch::position(x, y));
            }
        }
    }

    let w = match window(app, id) {
        Some(w) => w,
        None => {
            if hidden {
                return; // when the notes come back
            }
            let Some(w) = create(app, &note) else { return };
            native::prepare(&w);
            place(app, &w, &note);
            let geom = Note { text: String::new(), rich: None, ..note.clone() };
            let mut map = st.windows.map.lock();
            let edit = map.remove(id).is_some_and(|w| w.edit);
            map.insert(id.into(), Win { geom, ready: false, shown: false, topmost: None, through: false, hole: false, edit, drag: None, missing: false, bar: None, start: None });
            return; // it appears after its interface has loaded (Ready)
        }
    };

    let (moved, topmost, show, hide, edit) = {
        let mut map = st.windows.map.lock();
        let Some(s) = map.get_mut(id) else { return };
        // While dragging and resizing, the window's place belongs to the user.
        let speaks = note.due && !s.geom.due;
        let moved = s.drag.is_none() && s.start.is_none() && !same_place(&s.geom, &note);
        if moved {
            s.geom = Note { text: String::new(), rich: None, ..note.clone() };
        }
        let visible = s.ready && !hidden;
        let topmost = (visible && (speaks || s.topmost != Some(on_top))).then_some(on_top);
        if topmost.is_some() {
            s.topmost = topmost;
        }
        let (show, hide) = (visible && !s.shown, !visible && s.shown);
        s.shown = visible;
        (moved, topmost, show, hide, visible && std::mem::take(&mut s.edit))
    };
    let _ = w.emit_to(w.label(), "note", &note);
    if moved {
        place(app, &w, &note);
    }
    if show {
        native::show(&w);
    }
    if hide {
        native::hide(&w);
    }
    if let Some(on) = topmost {
        native::set_topmost(&w, on);
    }
    if edit {
        native::focus(&w);
        let _ = w.emit_to(w.label(), "edit", ());
    }
}

fn create(app: &AppHandle, n: &Note) -> Option<WebviewWindow> {
    let r = geometry::window_rect(n, None);
    let built = WebviewWindowBuilder::new(app, label(&n.id), WebviewUrl::App(format!("index.html#note/{}", n.id).into()))
        .title("Perecix Notes")
        .inner_size(r.w, r.h)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .skip_taskbar(true)
        .accept_first_mouse(true)
        .visible_on_all_workspaces(true)
        .focused(false)
        .visible(false)
        .build();
    match built {
        Ok(w) => {
            let (a, id) = (app.clone(), n.id.clone());
            w.on_window_event(move |ev| match ev {
                // Alt+F4 on the note: hides it, it can be brought back from the main window.
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    state::update_note(&a, &id, &Patch { visible: Some(false), ..Patch::default() });
                }
                WindowEvent::Moved(_) => {
                    if let Some(d) = a.state::<AppState>().windows.map.lock().get_mut(&id).and_then(|w| w.drag.as_mut()) {
                        *d = Instant::now();
                    }
                }
                _ => {}
            });
            Some(w)
        }
        Err(e) => {
            eprintln!("the note's window was not created: {e}");
            None
        }
    }
}

// --- moving, resizing, rotating ---

pub fn start_drag(app: &AppHandle, id: &str) {
    let Some(w) = window(app, id) else { return };
    if let Some(s) = app.state::<AppState>().windows.map.lock().get_mut(id) {
        s.drag = Some(Instant::now());
    }
    let _ = w.start_dragging();
}

/// The end of dragging: the note's new place from the window's real place.
fn end_drag(app: &AppHandle, id: &str) {
    let st = app.state::<AppState>();
    let Some(w) = window(app, id) else { return };
    let (Ok(p), Ok(size)) = (w.outer_position(), w.outer_size()) else { return };
    let (cx, cy) = (p.x as f64 + size.width as f64 / 2.0, p.y as f64 + size.height as f64 / 2.0);
    let screens = native::screens(app);
    let Some(s) = screens.iter().find(|s| s.full.contains(cx, cy)).or(screens.first()) else { return };
    let (lx, ly) = s.to_logical(cx, cy);
    *st.windows.screens.lock() = screens;
    let pos = {
        let mut map = st.windows.map.lock();
        let Some(win) = map.get_mut(id) else { return };
        win.drag = None;
        let pos = geometry::pos_of_center(&win.geom, lx, ly);
        (win.geom.x, win.geom.y) = (Some(pos.0), Some(pos.1));
        pos
    };
    state::update_note(app, id, &Patch::position(pos.0, pos.1));
}

/// While resizing and rotating, the window follows the paper; it is saved at the end (`commit`).
pub fn layout(app: &AppHandle, id: &str, w: i32, h: i32, rotation: f64, commit: bool) {
    let st = app.state::<AppState>();
    let look = Patch::clean(&serde_json::json!({ "w": w, "h": h, "rotation": rotation })).look;
    let geom = {
        let mut map = st.windows.map.lock();
        let Some(s) = map.get_mut(id) else { return };
        let start = s.start.get_or_insert_with(|| s.geom.clone()).clone();
        let (nw, nh) = (look.w.unwrap_or(start.w), look.h.unwrap_or(start.h));
        let mut g = start.clone();
        if (nw, nh) != (start.w, start.h) {
            let (x, y) = geometry::resize_keep_corner(&start, nw, nh);
            (g.x, g.y, g.w, g.h) = (Some(x), Some(y), nw, nh);
        }
        g.rotation = look.rotation.unwrap_or(start.rotation);
        if g.is_flat() {
            // A folded one turns around the middle of what is seen of it.
            let (cx, cy) = geometry::center(&start);
            let (x, y) = geometry::pos_of_center(&g, cx, cy);
            (g.x, g.y) = (Some(x), Some(y));
        }
        s.geom = g.clone();
        if commit {
            s.start = None;
        }
        g
    };
    if let Some(win) = window(app, id) {
        place(app, &win, &geom);
    }
    if commit {
        state::update_note(app, id, &Patch { look: Look { x: geom.x, y: geom.y, ..look }, ..Patch::default() });
    }
}

/// The place of the editing bar beside a complex note. The window has room for it all the time, so that nothing jumps when
/// the writing begins. `size`: with everything open, `open`: how high it is now.
pub fn set_bar(app: &AppHandle, id: &str, size: Option<(f64, f64)>, open: f64) -> Option<Bar> {
    let st = app.state::<AppState>();
    let screens = st.windows.screens(app);
    let (bar, geom, moved) = {
        let mut map = st.windows.map.lock();
        let s = map.get_mut(id)?;
        let (cx, cy) = geometry::center(&s.geom);
        let bar = size.zip(geometry::screen_at(&screens, cx, cy)).map(|((w, h), screen)| Bar::beside(&s.geom, screen.logical_work(), w, h, open));
        let place = |b: Option<Bar>| b.map(|b| Bar { open: 0.0, ..b });
        let moved = place(s.bar) != place(bar) && s.drag.is_none();
        s.bar = bar;
        (bar, s.geom.clone(), moved)
    };
    if let Some(w) = window(app, id).filter(|_| moved) {
        place(app, &w, &geom);
    }
    bar
}

pub fn reset_position(app: &AppHandle, id: &str) {
    let st = app.state::<AppState>();
    let Some(main) = st.windows.screens(app).first().copied() else { return };
    let patch = {
        let s = st.store.lock();
        let Some(n) = s.get(id) else { return };
        let index = s.ids().iter().position(|i| i == id).unwrap_or(0);
        let (x, y) = geometry::centered(main.logical_work(), n, index);
        Patch { visible: Some(true), done: Some(false), ..Patch::position(x, y) }
    };
    state::update_note(app, id, &patch);
}

// --- new notes ---

/// A new note next to the mouse, ready for writing.
pub fn new_at_cursor(app: &AppHandle) {
    new_near_cursor(app, 10.0);
}

/// `edge`: this far at least from the edges of the screen.
pub fn new_near_cursor(app: &AppHandle, edge: f64) {
    state::set_hidden_all(app, false);
    let st = app.state::<AppState>();
    let screens = st.windows.screens(app);
    let mut patch = Patch::default();
    if let Some((x, y)) = native::cursor_logical(app, &screens) {
        if let Some(s) = geometry::screen_at(&screens, x, y) {
            let n = Note::default();
            let (x, y) = geometry::clamp_into(s.logical_work(), x + 16.0, y - n.h as f64 / 3.0, n.w, n.h, edge);
            patch = Patch::position(x, y);
        }
    }
    let n = state::create_note(app, &patch);
    st.windows.send(Job::Edit(n.id));
}

// --- watchers ---

/// Perecix Capture hides the notes for the moment of a picture. If it was stopped just then, they come back from here.
#[cfg(windows)]
fn show_missing(app: &AppHandle) {
    let st = app.state::<AppState>();
    let shown: Vec<String> = st.windows.map.lock().iter().filter(|(_, s)| s.shown).map(|(id, _)| id.clone()).collect();
    for id in shown {
        let Some(w) = window(app, &id) else { continue };
        // The main thread answers this, and that may be waiting for the map just then: it must not be locked here.
        let missing = w.is_visible().is_ok_and(|v| !v);
        let was = st.windows.map.lock().get_mut(&id).filter(|s| s.shown).is_some_and(|s| std::mem::replace(&mut s.missing, missing));
        if missing && was {
            native::show(&w);
        }
    }
}

/// While Perecix Capture records a video without the notes, they are on the screen, but not in what is recorded of it.
/// On a Mac it can leave them out by itself.
#[cfg(windows)]
fn leave_out_of_video(app: &AppHandle, was: bool) -> bool {
    let out = perecix_tabs::window::shared(app, |s| s.running("notes-out")).unwrap_or(false);
    if out || was {
        for (l, w) in app.webview_windows() {
            if l.starts_with("note-") || l.starts_with("tab") {
                let _ = w.set_content_protected(out);
            }
        }
    }
    out
}

/// Restores "always on top" if the system or another program has taken it away.
fn keep_topmost(app: &AppHandle) {
    let want: Vec<_> = app.state::<AppState>().windows.map.lock().iter().filter(|(_, w)| w.shown).filter_map(|(id, w)| Some((id.clone(), w.topmost?))).collect();
    for (id, on) in want {
        if let Some(w) = window(app, &id) {
            if native::is_topmost(&w).is_some_and(|now| now != on) {
                native::set_topmost(&w, on);
            }
        }
    }
}

/// Follows the mouse: off the paper (shadow, empty corners) and in click-through mode the click belongs to the
/// window below; in click-through mode the note is transparent around the mouse.
fn watch_mouse(app: &AppHandle) {
    let st = app.state::<AppState>();
    let mut screens_at = Instant::now();
    let mut tick_at = Instant::now();
    #[cfg(windows)]
    let (mut out, mut out_at, mut perecix) = (false, Instant::now(), HashMap::new());
    loop {
        std::thread::sleep(Duration::from_millis(30));
        if tick_at.elapsed() > Duration::from_secs(1) {
            tick_at = Instant::now();
            state::tick(app);
        }
        if screens_at.elapsed() > Duration::from_secs(3) {
            screens_at = Instant::now();
            let s = native::screens(app);
            if !s.is_empty() {
                *st.windows.screens.lock() = s;
            }
            keep_topmost(app);
            #[cfg(windows)]
            {
                show_missing(app);
                perecix.clear(); // another program may have got the number of an ended one
            }
        }
        #[cfg(windows)]
        if out_at.elapsed() > Duration::from_millis(400) {
            out_at = Instant::now();
            out = leave_out_of_video(app, out);
        }
        if st.windows.map.lock().is_empty() {
            continue;
        }
        #[cfg(windows)]
        native::raise_tabs(&mut perecix);
        let screens = st.windows.screens(app);
        let Some((x, y)) = native::cursor_logical(app, &screens) else { continue };
        let down = native::mouse_down();
        let clickthrough = st.settings.lock().clickthrough;
        let (mut dropped, mut through, mut holes) = (Vec::new(), Vec::new(), Vec::new());
        for (id, w) in st.windows.map.lock().iter_mut() {
            if let Some(last) = w.drag {
                // Where the system does not tell the button's state, the end is shown by the movement stopping.
                if !down.unwrap_or(last.elapsed() < Duration::from_millis(400)) {
                    dropped.push(id.clone());
                }
                continue;
            }
            if !w.shown {
                continue;
            }
            let clickthrough = clickthrough && !w.geom.due;
            let want = clickthrough || !(geometry::hit(&w.geom, x, y) || w.bar.is_some_and(|b| b.hit(&w.geom, x, y)));
            if want != w.through && (clickthrough || w.start.is_none() && down != Some(true)) {
                w.through = want;
                through.push((id.clone(), want));
            }
            let r = geometry::window_rect(&w.geom, w.bar.as_ref());
            let near = clickthrough && x > r.x - HOLE_RADIUS && x < r.right() + HOLE_RADIUS && y > r.y - HOLE_RADIUS && y < r.bottom() + HOLE_RADIUS;
            if near || w.hole {
                w.hole = near;
                holes.push((id.clone(), near.then_some(Hole { x: x - r.x, y: y - r.y, r: HOLE_RADIUS })));
            }
        }
        dropped.iter().for_each(|id| end_drag(app, id));
        for (id, on) in through {
            if let Some(w) = window(app, &id) {
                native::set_through(&w, on);
            }
        }
        for (id, hole) in holes {
            let l = label(&id);
            let _ = app.emit_to(l.as_str(), "hole", hole);
        }
    }
}

/// When the computer is unlocked or wakes up, the hidden notes come back, and it syncs at once.
fn watch_session(app: &AppHandle) {
    let mut d = ResumeDetector::new(now(), native::screen_locked());
    loop {
        std::thread::sleep(Duration::from_secs(3));
        if d.step(now(), native::screen_locked()) {
            state::set_hidden_all(app, false);
            app.state::<AppState>().sync.kick();
        }
    }
}

// --- main window ---

pub fn open_main(app: &AppHandle, route: &str) {
    if let Some(w) = app.get_webview_window(MAIN) {
        let _ = w.unminimize();
        let _ = w.show();
        to_front(&w);
        if !route.is_empty() {
            let _ = w.emit_to(MAIN, "navigate", route);
        }
        return;
    }
    let (app, url) = (app.clone(), format!("index.html#main/{route}"));
    // On a separate thread: on Windows creating a window from an event handler can get stuck.
    std::thread::spawn(move || {
        let built = WebviewWindowBuilder::new(&app, MAIN, WebviewUrl::App(url.into())).title("Perecix Notes").inner_size(1080.0, 720.0).min_inner_size(720.0, 480.0).center().build();
        if let Ok(w) = built {
            to_front(&w);
        }
    });
}

fn to_front(w: &WebviewWindow) {
    let _ = w.set_focus();
    // macOS does not always let the app come forward (e.g. while a password field of another one is being typed into): the
    // window should be on top even then.
    #[cfg(target_os = "macos")]
    native::show(w);
}
