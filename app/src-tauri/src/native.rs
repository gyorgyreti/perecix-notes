//! System calls for which Tauri has no tool (or not a fine enough one): showing the note windows without
//! taking the keyboard focus, letting clicks through, the state of the mouse and the screen lock.

use notes_core::geometry::{Rect, Screen};
use tauri::{AppHandle, WebviewWindow};

#[cfg(windows)]
mod imp {
    use std::collections::HashMap;

    use super::*;
    use windows_sys::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM, POINT, RECT};
    use windows_sys::Win32::System::StationsAndDesktops::{CloseDesktop, OpenInputDesktop, DESKTOP_SWITCHDESKTOP};
    use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    fn hwnd(w: &WebviewWindow) -> Option<HWND> {
        w.hwnd().ok().map(|h| h.0 as HWND)
    }

    /// Several threads set the window styles (showing, following the mouse). Only one thread at a time can read and
    /// write back the style: otherwise the write would undo the "always on top" mark set meanwhile.
    static STYLES: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

    /// Tao sets the window frame only at creation; after that we change everything here, because tao would write back
    /// the styles from its own records.
    fn set_ex(h: HWND, on: u32, off: u32) {
        let _one = STYLES.lock();
        unsafe {
            let old = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
            let new = (old | on) & !off;
            if new != old {
                SetWindowLongPtrW(h, GWL_EXSTYLE, new as isize);
            }
        }
    }

    /// This app's tab and its panel.
    static OURS: parking_lot::Mutex<Vec<isize>> = parking_lot::Mutex::new(Vec::new());

    /// This window is to be seen above the notes, see `raise_tabs`.
    pub fn above_notes(w: &WebviewWindow) {
        if let Some(h) = hwnd(w) {
            OURS.lock().push(h as isize);
        }
    }

    /// Whether the program is another Perecix app.
    fn is_perecix(pid: u32) -> bool {
        unsafe {
            let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if p.is_null() {
                return false;
            }
            let (mut path, mut n) = ([0u16; 1024], 1024);
            let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, path.as_mut_ptr(), &mut n) != 0;
            CloseHandle(p);
            let path = String::from_utf16_lossy(&path[..if ok { n as usize } else { 0 }]).to_lowercase();
            path.rsplit('\\').next().is_some_and(|exe| exe.starts_with("perecix") && !exe.starts_with("perecix-notes") || exe == "george-safe.exe")
        }
    }

    /// The windows that are always on top, the uppermost first.
    fn topmost() -> Vec<HWND> {
        unsafe extern "system" fn each(h: HWND, list: LPARAM) -> BOOL {
            // They come before all the others.
            if GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST == 0 {
                return 0;
            }
            (*(list as *mut Vec<HWND>)).push(h);
            1
        }
        let mut list = Vec::new();
        unsafe { EnumWindows(Some(each), &mut list as *mut Vec<HWND> as LPARAM) };
        list
    }

    /// The tabs and the panels of the Perecix apps stay above the notes. All of them are "always on top", and among those
    /// the last one touched covers the others. The hidden ones are lifted too, so that a panel opens above the notes at once.
    /// `known`: which programs are Perecix apps.
    pub fn raise_tabs(known: &mut HashMap<u32, bool>) {
        let (list, ours, me) = (topmost(), OURS.lock().clone(), std::process::id());
        let mut first_note = None;
        let mut covered = Vec::new();
        for (i, h) in list.iter().enumerate() {
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(*h, &mut pid) };
            if pid != me && !*known.entry(pid).or_insert_with(|| is_perecix(pid)) {
                continue;
            }
            // Not the helper windows of the system in the same program.
            let mut class = [0u16; 32];
            let n = unsafe { GetClassNameW(*h, class.as_mut_ptr(), class.len() as i32) };
            if String::from_utf16_lossy(&class[..n.max(0) as usize]) != "Tauri Window" {
                continue;
            }
            if pid == me && !ours.contains(&(*h as isize)) {
                first_note.get_or_insert(i);
            } else if first_note.is_some() {
                covered.push(*h);
            }
        }
        let Some(first) = first_note else { return };
        // Right above the uppermost note, not above the windows of other programs. From the last one, to keep their order.
        let after = if first == 0 { HWND_TOPMOST } else { list[first - 1] };
        for h in covered.into_iter().rev() {
            unsafe { SetWindowPos(h, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS) };
        }
    }

    /// Tool window: not shown in the taskbar and the Alt+Tab list.
    pub fn prepare(w: &WebviewWindow) {
        if let Some(h) = hwnd(w) {
            set_ex(h, WS_EX_TOOLWINDOW, WS_EX_APPWINDOW);
        }
    }

    pub fn set_through(w: &WebviewWindow, on: bool) {
        if let Some(h) = hwnd(w) {
            let bits = WS_EX_TRANSPARENT | WS_EX_LAYERED;
            if on {
                set_ex(h, bits, 0);
            } else {
                set_ex(h, 0, bits);
            }
        }
    }

    pub fn show(w: &WebviewWindow) {
        if let Some(h) = hwnd(w) {
            unsafe { ShowWindow(h, SW_SHOWNOACTIVATE) };
        }
    }

    pub fn hide(w: &WebviewWindow) {
        if let Some(h) = hwnd(w) {
            unsafe { ShowWindow(h, SW_HIDE) };
        }
    }

    pub fn set_topmost(w: &WebviewWindow, on: bool) {
        if let Some(h) = hwnd(w) {
            let after = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
            let _one = STYLES.lock();
            unsafe { SetWindowPos(h, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
        }
    }

    pub fn is_topmost(w: &WebviewWindow) -> Option<bool> {
        hwnd(w).map(|h| unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST != 0)
    }

    pub fn focus(w: &WebviewWindow) {
        if let Some(h) = hwnd(w) {
            unsafe {
                SetWindowPos(h, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
                SetForegroundWindow(h);
            }
        }
        let _ = AsRef::<tauri::Webview>::as_ref(w).set_focus();
    }

    pub fn set_bounds(w: &WebviewWindow, r: Rect, s: &Screen) {
        let Some(h) = hwnd(w) else { return };
        let (cx, cy) = s.to_physical(r.x + r.w / 2.0, r.y + r.h / 2.0);
        let (pw, ph) = ((r.w * s.scale).round() as i32, (r.h * s.scale).round() as i32);
        let (x, y) = ((cx - pw as f64 / 2.0).round() as i32, (cy - ph as f64 / 2.0).round() as i32);
        // When it crosses to a screen of another scale, the system resizes the window: we set it a second time then.
        for _ in 0..2 {
            unsafe {
                SetWindowPos(h, std::ptr::null_mut(), x, y, pw, ph, SWP_NOZORDER | SWP_NOACTIVATE);
                let mut now = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                GetWindowRect(h, &mut now);
                if (now.left, now.top, now.right - now.left, now.bottom - now.top) == (x, y, pw, ph) {
                    break;
                }
            }
        }
    }

    pub fn cursor(_app: &AppHandle) -> Option<(f64, f64)> {
        let mut p = POINT { x: 0, y: 0 };
        (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x as f64, p.y as f64))
    }

    pub fn mouse_down() -> Option<bool> {
        // The top bit shows whether it is pressed now; with swapped buttons the right one is the "left".
        unsafe {
            let key = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { 0x02 } else { 0x01 };
            Some((GetAsyncKeyState(key) as u16 & 0x8000) != 0)
        }
    }

    pub fn screen_locked() -> bool {
        unsafe {
            let h = OpenInputDesktop(0, 0, DESKTOP_SWITCHDESKTOP);
            if h.is_null() {
                return true;
            }
            CloseDesktop(h);
            false
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use tauri::{LogicalPosition, LogicalSize};

    fn on_window(w: &WebviewWindow, f: impl FnOnce(*mut AnyObject) + Send + 'static) {
        let w2 = w.clone();
        let _ = w.run_on_main_thread(move || {
            if let Ok(p) = w2.ns_window() {
                f(p as *mut AnyObject);
            }
        });
    }

    /// Visible on every desktop and above full-screen programs too.
    pub fn prepare(w: &WebviewWindow) {
        on_window(w, |win| unsafe {
            // CanJoinAllSpaces | Stationary | IgnoresCycle | FullScreenAuxiliary
            let behavior: usize = (1 << 0) | (1 << 4) | (1 << 6) | (1 << 8);
            let _: () = msg_send![win, setCollectionBehavior: behavior];
        });
    }
    pub fn set_through(w: &WebviewWindow, on: bool) {
        let _ = w.set_ignore_cursor_events(on);
    }
    pub fn show(w: &WebviewWindow) {
        on_window(w, |win| unsafe {
            let _: () = msg_send![win, orderFrontRegardless];
        });
    }
    pub fn hide(w: &WebviewWindow) {
        on_window(w, |win| unsafe {
            let _: () = msg_send![win, orderOut: std::ptr::null_mut::<AnyObject>()];
        });
    }
    /// One level below the usual "always on top" (3), where the tabs and the panels of the Perecix apps are.
    pub fn set_topmost(w: &WebviewWindow, on: bool) {
        on_window(w, move |win| unsafe {
            let level: isize = if on { 2 } else { 0 };
            let _: () = msg_send![win, setLevel: level];
        });
    }
    pub fn is_topmost(_w: &WebviewWindow) -> Option<bool> {
        None
    }
    pub fn focus(w: &WebviewWindow) {
        let _ = w.set_focus();
    }
    pub fn set_bounds(w: &WebviewWindow, r: Rect, _s: &Screen) {
        let _ = w.set_size(LogicalSize::new(r.w, r.h));
        let _ = w.set_position(LogicalPosition::new(r.x, r.y));
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CGPoint {
        x: f64,
        y: f64,
    }
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn CGEventCreate(source: *const std::ffi::c_void) -> *const std::ffi::c_void;
        fn CGEventGetLocation(event: *const std::ffi::c_void) -> CGPoint;
        fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
        fn CGSessionCopyCurrentDictionary() -> core_foundation::dictionary::CFDictionaryRef;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(o: *const std::ffi::c_void);
    }

    /// In points, from the main screen's top left corner.
    pub fn cursor(_app: &AppHandle) -> Option<(f64, f64)> {
        unsafe {
            let e = CGEventCreate(std::ptr::null());
            if e.is_null() {
                return None;
            }
            let p = CGEventGetLocation(e);
            CFRelease(e);
            Some((p.x, p.y))
        }
    }

    pub fn mouse_down() -> Option<bool> {
        // kCGEventSourceStateHIDSystemState = 1, kCGMouseButtonLeft = 0
        Some(unsafe { CGEventSourceButtonState(1, 0) })
    }

    pub fn screen_locked() -> bool {
        use core_foundation::base::{CFType, TCFType};
        use core_foundation::boolean::CFBoolean;
        use core_foundation::dictionary::CFDictionary;
        use core_foundation::string::CFString;
        unsafe {
            let raw = CGSessionCopyCurrentDictionary();
            if raw.is_null() {
                return false;
            }
            let dict: CFDictionary<CFString, CFType> = CFDictionary::wrap_under_create_rule(raw);
            dict.find(CFString::from_static_string("CGSSessionScreenIsLocked")).and_then(|v| v.downcast::<CFBoolean>()).map(bool::from).unwrap_or(false)
        }
    }
}

/// On Linux the app runs only for development, with Tauri's own tools.
#[cfg(not(any(windows, target_os = "macos")))]
mod imp {
    use super::*;
    use tauri::{PhysicalPosition, PhysicalSize};

    pub fn prepare(_w: &WebviewWindow) {}
    pub fn set_through(w: &WebviewWindow, on: bool) {
        let _ = w.set_ignore_cursor_events(on);
    }
    pub fn show(w: &WebviewWindow) {
        let _ = w.show();
    }
    pub fn hide(w: &WebviewWindow) {
        let _ = w.hide();
    }
    pub fn set_topmost(w: &WebviewWindow, on: bool) {
        let _ = w.set_always_on_top(on);
    }
    pub fn is_topmost(_w: &WebviewWindow) -> Option<bool> {
        None
    }
    pub fn focus(w: &WebviewWindow) {
        let _ = w.set_focus();
    }
    pub fn set_bounds(w: &WebviewWindow, r: Rect, s: &Screen) {
        let (x, y) = s.to_physical(r.x, r.y);
        let _ = w.set_size(PhysicalSize::new((r.w * s.scale).round() as u32, (r.h * s.scale).round() as u32));
        let _ = w.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
    }
    pub fn cursor(app: &AppHandle) -> Option<(f64, f64)> {
        app.cursor_position().ok().map(|p| (p.x, p.y))
    }
    pub fn mouse_down() -> Option<bool> {
        use x11_dl::xlib::{Button1Mask, Xlib};
        thread_local!(static X: Option<(Xlib, usize)> = Xlib::open().ok().and_then(|x| {
            let d = unsafe { (x.XOpenDisplay)(std::ptr::null()) } as usize;
            (d != 0).then_some((x, d))
        }));
        X.with(|x| {
            let (x, d) = x.as_ref()?;
            let d = *d as *mut _;
            let (mut root, mut child, mut xy, mut mask) = (0, 0, [0; 4], 0);
            let [a, b, c, e] = &mut xy;
            unsafe { (x.XQueryPointer)(d, (x.XDefaultRootWindow)(d), &mut root, &mut child, a, b, c, e, &mut mask) };
            Some(mask & Button1Mask != 0)
        })
    }
    pub fn screen_locked() -> bool {
        false
    }
}

pub use imp::*;

/// The mouse's place in the notes' (logical) coordinates.
pub fn cursor_logical(app: &AppHandle, screens: &[Screen]) -> Option<(f64, f64)> {
    let (x, y) = cursor(app)?;
    if cfg!(target_os = "macos") {
        return Some((x, y));
    }
    let s = screens.iter().find(|s| s.full.contains(x, y)).or(screens.first())?;
    Some(s.to_logical(x, y))
}

/// The screens, the main one first.
pub fn screens(app: &AppHandle) -> Vec<Screen> {
    let primary = app.primary_monitor().ok().flatten().map(|m| *m.position());
    let mut list: Vec<(bool, Screen)> = app
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| {
            let (p, s, w) = (m.position(), m.size(), m.work_area());
            let full = Rect::new(p.x as f64, p.y as f64, s.width as f64, s.height as f64);
            let work = Rect::new(w.position.x as f64, w.position.y as f64, w.size.width as f64, w.size.height as f64);
            (Some(*p) != primary, Screen { full, work, scale: m.scale_factor(), points: cfg!(target_os = "macos") })
        })
        .collect();
    list.sort_by_key(|(other, _)| *other);
    list.into_iter().map(|(_, s)| s).collect()
}
