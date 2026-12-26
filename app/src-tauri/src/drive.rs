//! For tests only (feature `drive`): commands on the standard input, one JSON in each line, answers on the output.
//! `{"window": "main", "js": "..."}`, `{"windows": true}`, `{"window": "main", "shot": "/path.tiff"}`,
//! `{"pointer": [x, y, button is down]}` for the tab at the edge.

use std::io::BufRead;

use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
            println!("DRIVE {}", one(&app, &v));
        }
        app.exit(0);
    });
}

fn one(app: &AppHandle, v: &Value) -> Value {
    if v["windows"] == true {
        return app
            .webview_windows()
            .iter()
            .map(|(l, w)| {
                let (p, s) = (w.outer_position().unwrap_or_default(), w.outer_size().unwrap_or_default());
                (l.clone(), json!({ "visible": w.is_visible().unwrap_or(false), "at": [p.x, p.y, s.width, s.height] }))
            })
            .collect::<serde_json::Map<_, _>>()
            .into();
    }
    if let Some(p) = v["pointer"].as_array() {
        let at = |i: usize| p.get(i).and_then(Value::as_f64).unwrap_or(0.0);
        *perecix_tabs::window::POINTER.lock().unwrap() = Some((at(0), at(1), p.get(2) == Some(&Value::Bool(true))));
        return Value::Null;
    }
    let Some(w) = v["window"].as_str().and_then(|l| app.get_webview_window(l)) else { return json!({ "error": "no window" }) };
    let (tx, rx) = std::sync::mpsc::channel::<Value>();
    if let Some(js) = v["js"].as_str() {
        let _ = w.eval_with_callback(js, move |r| {
            let _ = tx.send(serde_json::from_str(&r).unwrap_or(Value::Null));
        });
    } else if let Some(_path) = v["shot"].as_str() {
        #[cfg(target_os = "macos")]
        shot(&w, _path.to_string(), tx);
    }
    rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap_or(json!({ "error": "no answer" }))
}

/// What the web view draws, also without the permission to see the screen.
#[cfg(target_os = "macos")]
fn shot(w: &tauri::WebviewWindow, path: String, tx: std::sync::mpsc::Sender<Value>) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    let _ = w.with_webview(move |v| {
        let v = v.inner().cast::<AnyObject>();
        let path = std::ffi::CString::new(path).unwrap_or_default();
        let done = block2::RcBlock::new(move |i: *mut AnyObject, _: *mut AnyObject| {
            let ok = !i.is_null()
                && unsafe {
                    let data: *mut AnyObject = msg_send![i, TIFFRepresentation];
                    let to: *mut AnyObject = msg_send![class!(NSString), stringWithUTF8String: path.as_ptr()];
                    msg_send![data, writeToFile: to, atomically: false]
                };
            let _ = tx.send(json!(ok));
        });
        let _: () = unsafe { msg_send![v, takeSnapshotWithConfiguration: std::ptr::null::<AnyObject>(), completionHandler: &*done] };
    });
}
