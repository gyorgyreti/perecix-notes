//! Az elforgatott cetli és az ablaka geometriája, és az átszámítás a képernyők fizikai képpontjai és a mentett
//! (logikai) koordináták között.
//!
//! A mentett koordináták a régi Post-it programéi (Qt): Windowson egy képernyő bal felső sarka a fizikai
//! helyén marad, és onnan mérve oszt a képernyő nagyításával; macOS-en végig pontban számol.

use crate::model::Note;

/// Hely az árnyéknak az ablakban a papír körül.
pub const MARGIN: f64 = 30.0;
pub const HEADER: f64 = 26.0;
/// Az átméretező sarok, és amennyivel a papíron túlnyúlik.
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

/// Egy képernyő: teljes és szabad (tálca nélküli) területe fizikai képpontban, és a nagyítása.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    pub full: Rect,
    pub work: Rect,
    pub scale: f64,
    /// macOS: a fizikai koordináta mindenhol a logikai szorozva a nagyítással.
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

/// Melyik képernyőn van a logikai pont; ha egyiken sem, akkor a legközelebbi. A lista első eleme a fő képernyő.
pub fn screen_at(screens: &[Screen], x: f64, y: f64) -> Option<&Screen> {
    let dist = |s: &Screen| {
        let r = s.logical_full();
        let dx = (r.x - x).max(x - r.right()).max(0.0);
        let dy = (r.y - y).max(y - r.bottom()).max(0.0);
        dx * dx + dy * dy
    };
    screens.iter().find(|s| s.logical_full().contains(x, y)).or_else(|| screens.iter().min_by(|a, b| dist(a).total_cmp(&dist(b))))
}

/// Vektor elforgatása (y lefelé nő, a pozitív szög az óramutató járása szerint).
pub fn rotate(x: f64, y: f64, deg: f64) -> (f64, f64) {
    let (s, c) = deg.to_radians().sin_cos();
    (x * c - y * s, x * s + y * c)
}

/// A cetli helye; ha még nincs, a képernyő jobb felső része, az `index` szerint eltolva.
pub fn center(n: &Note) -> (f64, f64) {
    (n.x.unwrap_or(0) as f64 + n.w as f64 / 2.0, n.y.unwrap_or(0) as f64 + n.h as f64 / 2.0)
}

/// Az ablak mérete, amelybe az elforgatott papír az árnyékával belefér.
pub fn window_size(w: i32, h: i32, rotation: f64) -> (f64, f64) {
    let (s, c) = rotation.to_radians().sin_cos();
    let (w, h) = (w as f64, h as f64);
    (((w * c).abs() + (h * s).abs() + 2.0 * MARGIN).ceil(), ((w * s).abs() + (h * c).abs() + 2.0 * MARGIN).ceil())
}

/// Az ablak logikai téglalapja. A papír közepe az ablak közepe.
pub fn window_rect(n: &Note) -> Rect {
    let (cx, cy) = center(n);
    let (w, h) = window_size(n.w, n.h, n.rotation);
    Rect::new(cx - w / 2.0, cy - h / 2.0, w, h)
}

/// A cetli helye az ablaka bal felső sarkából.
pub fn note_pos(n: &Note, win_x: f64, win_y: f64) -> (i32, i32) {
    let (w, h) = window_size(n.w, n.h, n.rotation);
    ((win_x + w / 2.0 - n.w as f64 / 2.0).round() as i32, (win_y + h / 2.0 - n.h as f64 / 2.0).round() as i32)
}

/// A papíron vagy az átméretező sarkon van-e a pont. Az árnyékon és az elforgatott papír melletti üres részen
/// a kattintás az alatta lévő ablaké.
pub fn hit(n: &Note, x: f64, y: f64) -> bool {
    let (cx, cy) = center(n);
    let (lx, ly) = rotate(x - cx, y - cy, -n.rotation);
    let (lx, ly) = (lx + n.w as f64 / 2.0, ly + n.h as f64 / 2.0);
    let (w, h) = (n.w as f64, n.h as f64);
    Rect::new(0.0, 0.0, w, h).contains(lx, ly) || Rect::new(w - GRIP, h - GRIP, GRIP + GRIP_OUT, GRIP + GRIP_OUT).contains(lx, ly)
}

/// Átméretezés úgy, hogy az (elforgatott) bal felső sarok a helyén maradjon. Az új hely.
pub fn resize_keep_corner(n: &Note, w: i32, h: i32) -> (i32, i32) {
    let (cx, cy) = center(n);
    let (dx, dy) = rotate(-n.w as f64 / 2.0, -n.h as f64 / 2.0, n.rotation);
    let (ex, ey) = rotate(-w as f64 / 2.0, -h as f64 / 2.0, n.rotation);
    ((cx + dx - ex - w as f64 / 2.0).round() as i32, (cy + dy - ey - h as f64 / 2.0).round() as i32)
}

/// Látszik-e a fejléc közepe valamelyik képernyőn (különben nem lehet megfogni a cetlit).
pub fn reachable(n: &Note, screens: &[Screen]) -> bool {
    let (cx, cy) = center(n);
    let (hx, hy) = rotate(0.0, HEADER / 2.0 - n.h as f64 / 2.0, n.rotation);
    screens.iter().any(|s| s.logical_work().contains(cx + hx, cy + hy))
}

/// Kezdőhely egy hely nélküli cetlinek: a fő képernyő jobb felső részén, lépcsőzve.
pub fn first_place(area: Rect, w: i32, index: usize) -> (i32, i32) {
    let k = (index % 10) as f64 * 30.0;
    ((area.right() - w as f64 - 40.0 - k).round() as i32, (area.y + 40.0 + k).round() as i32)
}

/// A fő képernyő közepe, kis eltolással, hogy több cetli ne takarja egymást.
pub fn centered(area: Rect, n: &Note, index: usize) -> (i32, i32) {
    let k = ((index % 8) as f64 - 4.0) * 25.0;
    ((area.x + area.w / 2.0 - n.w as f64 / 2.0 + k).round() as i32, (area.y + area.h / 2.0 - n.h as f64 / 2.0 + k).round() as i32)
}

/// A területen belülre tolja a cetlit.
pub fn clamp_into(area: Rect, x: f64, y: f64, w: i32, h: i32, pad: f64) -> (i32, i32) {
    let cx = x.min(area.right() - w as f64 - pad).max(area.x + pad);
    let cy = y.min(area.bottom() - h as f64 - pad).max(area.y + pad);
    (cx.round() as i32, cy.round() as i32)
}
