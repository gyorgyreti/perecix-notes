//! Arranging the visible notes on the main screen.

use rand::Rng;

use crate::geometry::Rect;
use crate::model::{natural_tilt, round1, Look, Note, Patch, PALETTE};

pub const MODES: [&str; 7] = ["grid", "color", "cascade", "right", "top", "board", "straighten"];

pub fn arrange(mode: &str, notes: &[Note], area: Rect) -> Vec<(String, Patch)> {
    let mut notes: Vec<&Note> = notes.iter().filter(|n| n.visible && !n.done).collect();
    if notes.is_empty() {
        return Vec::new();
    }
    let place = |n: &Note, x: f64, y: f64, rotation: f64| {
        let look = Look { x: Some(x.round() as i32), y: Some(y.round() as i32), rotation: Some(rotation), ..Look::default() };
        (n.id.clone(), Patch { look, ..Patch::default() })
    };
    let (gap, pad) = (18.0, 24.0);
    let (l, t, r, b) = (area.x + pad, area.y + pad, area.right() - pad, area.bottom() - pad);
    let count = notes.len();
    let max_w = notes.iter().map(|n| n.w).max().unwrap_or(0) as f64;
    let max_h = notes.iter().map(|n| n.height()).max().unwrap_or(0) as f64;
    let tilt = || natural_tilt(2.5);
    let mut out = Vec::with_capacity(count);
    match mode {
        "straighten" => {
            for n in notes {
                out.push((n.id.clone(), Patch { look: Look { rotation: Some(0.0), ..Look::default() }, ..Patch::default() }));
            }
        }
        "grid" | "color" => {
            if mode == "color" {
                notes.sort_by_key(|n| PALETTE.iter().position(|c| *c == n.color).unwrap_or(PALETTE.len()));
            }
            let (cw, mut ch) = (max_w + gap, max_h + gap);
            let cols = (((r - l + gap) / cw).floor() as usize).max(1);
            let rows = count.div_ceil(cols);
            // If they do not fit, the rows overlap.
            if rows > 1 && rows as f64 * ch > b - t {
                ch = ((b - t - max_h) / (rows - 1) as f64).max(60.0);
            }
            for (i, n) in notes.iter().enumerate() {
                out.push(place(n, l + (i % cols) as f64 * cw, t + (i / cols) as f64 * ch, tilt()));
            }
        }
        "cascade" => {
            let step = 32.0;
            let per = (((r - l - 300.0).min(b - t - 260.0) / step).floor() as i64).max(1) as usize;
            for (i, n) in notes.iter().enumerate() {
                let (k, block) = ((i % per) as f64, (i / per) as f64);
                out.push(place(n, l + 60.0 + k * step + block * 60.0, t + 40.0 + k * step, tilt()));
            }
        }
        "right" => {
            let (mut x, mut y, mut col) = (r, t, 0.0f64);
            for n in notes {
                let (w, h) = (n.w as f64, n.height() as f64);
                if y + h > b && y > t {
                    x -= col + gap;
                    y = t;
                    col = 0.0;
                }
                out.push(place(n, x - w, y, tilt()));
                y += h + gap;
                col = col.max(w);
            }
        }
        "top" => {
            let (mut x, mut y, mut row) = (l, t, 0.0f64);
            for n in notes {
                let (w, h) = (n.w as f64, n.height() as f64);
                if x + w > r && x > l {
                    y += row + gap;
                    x = l;
                    row = 0.0;
                }
                out.push(place(n, x, y, tilt()));
                x += w + gap;
                row = row.max(h);
            }
        }
        "board" => {
            // Cork board: divided into a grid, with random offsets and tilts.
            let mut rng = rand::thread_rng();
            let cols = (((r - l) / (max_w + 2.0 * gap)).floor() as usize).max(1);
            let rows = count.div_ceil(cols);
            let cw = (r - l) / cols as f64;
            let ch = if rows > 1 { ((b - t) / rows as f64).max((max_h + 2.0 * gap) * 0.6) } else { b - t };
            for (i, n) in notes.iter().enumerate() {
                let jx = (cw - n.w as f64 - gap).max(0.0) * rng.gen::<f64>();
                let jy = (ch.min(b - t) - n.height() as f64 - gap).max(0.0) * rng.gen::<f64>();
                out.push(place(n, l + (i % cols) as f64 * cw + jx, t + (i / cols) as f64 * ch + jy, round1(rng.gen_range(-7.0..7.0))));
            }
        }
        _ => {}
    }
    out
}
