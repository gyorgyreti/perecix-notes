//! The geometry of a rotated note and its window, and the conversion between the screens' physical pixels and the saved
//! (logical) coordinates.
//!
//! The saved coordinates are those of the old Post-it program (Qt): on Windows a screen's top left corner stays at its
//! physical place, and distances from there are divided by the screen's scale; on macOS everything is in points.

use crate::model::Note;

/// Room for the shadow in the window around the paper.
pub const MARGIN: f64 = 30.0;
pub const HEADER: f64 = 26.0;
/// The resizing corner, and how far it reaches beyond the paper.
pub const GRIP: f64 = 28.0;
pub const GRIP_OUT: f64 = 8.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
}

/// A screen: its whole and its free area (without the taskbar) in physical pixels, and its scale.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    pub full: Rect,
    pub work: Rect,
    pub scale: f64,
    /// macOS: the physical coordinate is the logical one times the scale everywhere.
    pub points: bool,
}

impl Screen {
    pub fn to_logical(&self, x: f64, y: f64) -> (f64, f64) {
        if self.points {
            (x / self.scale, y / self.scale)
        } else {
            (self.full.x + (x - self.full.x) / self.scale, self.full.y + (y - self.full.y) / self.scale)
        }
    }

    pub fn to_physical(&self, x: f64, y: f64) -> (f64, f64) {
        if self.points {
            (x * self.scale, y * self.scale)
        } else {
            (self.full.x + (x - self.full.x) * self.scale, self.full.y + (y - self.full.y) * self.scale)
        }
    }

    fn logical_rect(&self, r: Rect) -> Rect {
        let (x, y) = self.to_logical(r.x, r.y);
        Rect::new(x, y, r.w / self.scale, r.h / self.scale)
    }
    pub fn logical_full(&self) -> Rect {
        self.logical_rect(self.full)
    }
    pub fn logical_work(&self) -> Rect {
        self.logical_rect(self.work)
    }
}

/// Which screen the logical point is on; if none, the nearest one. The list's first item is the main screen.
pub fn screen_at(screens: &[Screen], x: f64, y: f64) -> Option<&Screen> {
    let dist = |s: &Screen| {
        let r = s.logical_full();
        let dx = (r.x - x).max(x - r.right()).max(0.0);
        let dy = (r.y - y).max(y - r.bottom()).max(0.0);
        dx * dx + dy * dy
    };
    screens.iter().find(|s| s.logical_full().contains(x, y)).or_else(|| screens.iter().min_by(|a, b| dist(a).total_cmp(&dist(b))))
}

/// Rotates a vector (y grows downwards, a positive angle is clockwise).
pub fn rotate(x: f64, y: f64, deg: f64) -> (f64, f64) {
    let (s, c) = deg.to_radians().sin_cos();
    (x * c - y * s, x * s + y * c)
}

/// From the centre of the whole paper to the centre of what is seen of it: the header of a folded one stays in its place.
fn fold_shift(n: &Note) -> (f64, f64) {
    rotate(0.0, (n.height() - n.h) as f64 / 2.0, n.rotation)
}

/// The centre of the paper as it is seen now.
pub fn center(n: &Note) -> (f64, f64) {
    let (dx, dy) = fold_shift(n);
    (n.x.unwrap_or(0) as f64 + n.w as f64 / 2.0 + dx, n.y.unwrap_or(0) as f64 + n.h as f64 / 2.0 + dy)
}

/// The note's place, if the centre of what is seen of it is here.
pub fn pos_of_center(n: &Note, cx: f64, cy: f64) -> (i32, i32) {
    let (dx, dy) = fold_shift(n);
    ((cx - dx - n.w as f64 / 2.0).round() as i32, (cy - dy - n.h as f64 / 2.0).round() as i32)
}

/// The size of the window that holds the rotated paper with its shadow.
pub fn window_size(w: i32, h: i32, rotation: f64) -> (f64, f64) {
    let (s, c) = rotation.to_radians().sin_cos();
    let (w, h) = (w as f64, h as f64);
    (((w * c).abs() + (h * s).abs() + 2.0 * MARGIN).ceil(), ((w * s).abs() + (h * c).abs() + 2.0 * MARGIN).ceil())
}

/// The editing bar beside the paper. The paper's centre stays the window's centre, so the window grows on both sides.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct Bar {
    /// Its place from the paper's centre, and its size with everything open.
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub below: bool,
    /// How high it is now, from its side at the paper. 0: it is not seen, only its place is kept.
    pub open: f64,
}

impl Bar {
    /// Above the paper; if there is no room for it there, below; and if not there either, at the top of the screen.
    pub fn beside(n: &Note, area: Rect, w: f64, h: f64, open: f64) -> Self {
        const GAP: f64 = 10.0;
        let (w, h) = (w.clamp(0.0, 2000.0), h.clamp(0.0, 1000.0));
        let (cx, cy) = center(n);
        let half = window_size(n.w, n.height(), n.rotation).1 / 2.0 - MARGIN;
        let x = (cx - w / 2.0).min(area.right() - w - GAP).max(area.x + GAP);
        let (above, under) = (cy - half - GAP - h, cy + half + GAP);
        let below = above < area.y && under + h <= area.bottom();
        let y = if below { under } else { above.max(area.y) };
        Self { x: x - cx, y: y - cy, w, h, below, open: open.clamp(0.0, h) }
    }

    pub fn hit(&self, n: &Note, x: f64, y: f64) -> bool {
        if n.is_flat() {
            return false;
        }
        let (cx, cy) = center(n);
        let top = if self.below { self.y } else { self.y + self.h - self.open };
        Rect::new(cx + self.x, cy + top, self.w, self.open).contains(x, y)
    }
}

/// The window's logical rectangle. The paper's centre is the window's centre.
pub fn window_rect(n: &Note, bar: Option<&Bar>) -> Rect {
    let (cx, cy) = center(n);
    let (mut w, mut h) = window_size(n.w, n.height(), n.rotation);
    if let Some(b) = bar.filter(|_| !n.is_flat()) {
        let reach = |from: f64, size: f64| (2.0 * ((from + size).max(-from) + MARGIN)).ceil();
        (w, h) = (w.max(reach(b.x, b.w)), h.max(reach(b.y, b.h)));
    }
    Rect::new(cx - w / 2.0, cy - h / 2.0, w, h)
}

/// The note's place from its window's top left corner.
pub fn note_pos(n: &Note, win_x: f64, win_y: f64) -> (i32, i32) {
    let (w, h) = window_size(n.w, n.height(), n.rotation);
    pos_of_center(n, win_x + w / 2.0, win_y + h / 2.0)
}

/// Whether the point is on the paper or the resizing corner. On the shadow and on the empty part next to the rotated
/// paper the click belongs to the window below.
pub fn hit(n: &Note, x: f64, y: f64) -> bool {
    let (cx, cy) = center(n);
    let (lx, ly) = rotate(x - cx, y - cy, -n.rotation);
    let (w, h) = (n.w as f64, n.height() as f64);
    let (lx, ly) = (lx + w / 2.0, ly + h / 2.0);
    Rect::new(0.0, 0.0, w, h).contains(lx, ly) || !n.is_flat() && Rect::new(w - GRIP, h - GRIP, GRIP + GRIP_OUT, GRIP + GRIP_OUT).contains(lx, ly)
}

/// Resizes so that the (rotated) top left corner stays in its place. The new place.
pub fn resize_keep_corner(n: &Note, w: i32, h: i32) -> (i32, i32) {
    let (cx, cy) = center(n);
    let (dx, dy) = rotate(-n.w as f64 / 2.0, -n.h as f64 / 2.0, n.rotation);
    let (ex, ey) = rotate(-w as f64 / 2.0, -h as f64 / 2.0, n.rotation);
    ((cx + dx - ex - w as f64 / 2.0).round() as i32, (cy + dy - ey - h as f64 / 2.0).round() as i32)
}

/// Whether the middle of the header is visible on any screen (otherwise the note can't be grabbed).
pub fn reachable(n: &Note, screens: &[Screen]) -> bool {
    let (cx, cy) = center(n);
    let (hx, hy) = rotate(0.0, HEADER / 2.0 - n.height() as f64 / 2.0, n.rotation);
    screens.iter().any(|s| s.logical_work().contains(cx + hx, cy + hy))
}

/// A starting place for a note without one: in the main screen's top right part, in steps.
pub fn first_place(area: Rect, w: i32, index: usize) -> (i32, i32) {
    let k = (index % 10) as f64 * 30.0;
    ((area.right() - w as f64 - 40.0 - k).round() as i32, (area.y + 40.0 + k).round() as i32)
}

/// The main screen's centre, with a small offset, so that several notes do not cover each other.
pub fn centered(area: Rect, n: &Note, index: usize) -> (i32, i32) {
    let k = ((index % 8) as f64 - 4.0) * 25.0;
    ((area.x + area.w / 2.0 - n.w as f64 / 2.0 + k).round() as i32, (area.y + area.h / 2.0 - n.h as f64 / 2.0 + k).round() as i32)
}

/// Pushes the note inside the area.
pub fn clamp_into(area: Rect, x: f64, y: f64, w: i32, h: i32, pad: f64) -> (i32, i32) {
    let cx = x.min(area.right() - w as f64 - pad).max(area.x + pad);
    let cy = y.min(area.bottom() - h as f64 - pad).max(area.y + pad);
    (cx.round() as i32, cy.round() as i32)
}
