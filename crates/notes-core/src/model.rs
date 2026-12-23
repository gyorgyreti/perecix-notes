//! Egy cetli mezői, alapértékei és az értékek ellenőrzése. A mezőnevek a régi Post-it programéi: a mentett
//! fájlok és a Drive-on lévő `postit.json` így mindkét programmal olvasható.

use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const PALETTE: [&str; 6] = ["#fff799", "#ffb8d9", "#c2f5b5", "#b3dcff", "#ffd08a", "#dcc2ff"];
pub const DEFAULT_W: i32 = 260;
pub const DEFAULT_H: i32 = 240;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub text: String,
    pub color: String,
    /// A cetli elforgatás nélküli bal felső sarka, logikai képpontban (lásd `geometry`).
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub w: i32,
    pub h: i32,
    pub rotation: f64,
    pub opacity: f64,
    pub topmost: bool,
    pub visible: bool,
    pub done: bool,
    pub font_size: i32,
    /// A tartalom (szöveg, kész) és a közös megjelenés utolsó módosítása, külön.
    pub updated: f64,
    pub look_updated: f64,
    /// Ki módosította utoljára (Google-fiók).
    pub by: String,
}

impl Default for Note {
    fn default() -> Self {
        Self {
            id: String::new(),
            text: String::new(),
            color: PALETTE[0].into(),
            x: None,
            y: None,
            w: DEFAULT_W,
            h: DEFAULT_H,
            rotation: 0.0,
            opacity: 1.0,
            topmost: true,
            visible: true,
            done: false,
            font_size: 12,
            updated: 0.0,
            look_updated: 0.0,
            by: String::new(),
        }
    }
}

/// Egy módosítás: csak a kitöltött mezők változnak, és már ellenőrzött értékek vannak benne.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Patch {
    pub text: Option<String>,
    pub done: Option<bool>,
    pub visible: Option<bool>,
    pub look: Look,
}

/// A megjelenés mezői. A hely (x, y) gépenként külön marad, a többi közös a gépek között.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Look {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotation: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topmost: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<i32>,
}

fn num(v: Option<&Value>) -> Option<f64> {
    v?.as_f64().filter(|n| n.is_finite())
}

pub fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// -180 és 180 fok közé.
pub fn normalize_angle(deg: f64) -> f64 {
    round1((deg + 180.0).rem_euclid(360.0) - 180.0)
}

fn valid_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

impl Look {
    /// Csak az ismert mezőket veszi át, ésszerű értéktartományba szorítva.
    pub fn clean(o: &Map<String, Value>) -> Self {
        Self {
            color: o.get("color").and_then(Value::as_str).filter(|s| valid_color(s)).map(str::to_lowercase),
            w: num(o.get("w")).map(|v| v.clamp(150.0, 2000.0) as i32),
            h: num(o.get("h")).map(|v| v.clamp(100.0, 2000.0) as i32),
            rotation: num(o.get("rotation")).map(normalize_angle),
            opacity: num(o.get("opacity")).map(|v| v.clamp(0.2, 1.0)),
            font_size: num(o.get("font_size")).map(|v| v.clamp(8.0, 48.0) as i32),
            topmost: o.get("topmost").and_then(Value::as_bool),
            x: num(o.get("x")).map(|v| v.round() as i32),
            y: num(o.get("y")).map(|v| v.round() as i32),
        }
    }

    pub fn of(n: &Note) -> Self {
        Self {
            color: Some(n.color.clone()),
            w: Some(n.w),
            h: Some(n.h),
            rotation: Some(n.rotation),
            opacity: Some(n.opacity),
            font_size: Some(n.font_size),
            topmost: Some(n.topmost),
            x: n.x,
            y: n.y,
        }
    }

    /// A gépek között közös rész (a hely nélkül).
    pub fn shared(&self) -> Self {
        Self { x: None, y: None, ..self.clone() }
    }

    pub fn apply(&self, n: &mut Note) {
        if let Some(v) = &self.color {
            n.color = v.clone();
        }
        n.w = self.w.unwrap_or(n.w);
        n.h = self.h.unwrap_or(n.h);
        n.rotation = self.rotation.unwrap_or(n.rotation);
        n.opacity = self.opacity.unwrap_or(n.opacity);
        n.font_size = self.font_size.unwrap_or(n.font_size);
        n.topmost = self.topmost.unwrap_or(n.topmost);
        n.x = self.x.or(n.x);
        n.y = self.y.or(n.y);
    }
}

impl Patch {
    pub fn clean(v: &Value) -> Self {
        let Some(o) = v.as_object() else { return Self::default() };
        Self {
            text: o.get("text").and_then(Value::as_str).map(String::from),
            done: o.get("done").and_then(Value::as_bool),
            visible: o.get("visible").and_then(Value::as_bool),
            look: Look::clean(o),
        }
    }

    pub fn position(x: i32, y: i32) -> Self {
        Self { look: Look { x: Some(x), y: Some(y), ..Look::default() }, ..Self::default() }
    }

    pub fn apply(&self, n: &mut Note) {
        if let Some(t) = &self.text {
            n.text = t.clone();
        }
        n.done = self.done.unwrap_or(n.done);
        n.visible = self.visible.unwrap_or(n.visible);
        self.look.apply(n);
    }
}

impl Note {
    /// Egy mentett cetli beolvasása; ami hiányzik vagy hibás, az alapértéket kap.
    pub fn from_value(v: &Value) -> Option<Self> {
        let o = v.as_object()?;
        let mut n = Note { id: o.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from).unwrap_or_else(new_id), ..Note::default() };
        if !o.contains_key("rotation") {
            n.rotation = natural_tilt(4.0);
        }
        Patch::clean(v).apply(&mut n);
        n.updated = num(o.get("updated")).unwrap_or(0.0);
        n.look_updated = num(o.get("look_updated")).unwrap_or(0.0);
        n.by = o.get("by").and_then(Value::as_str).unwrap_or_default().into();
        Some(n)
    }
}

pub fn new_id() -> String {
    format!("{:08x}", rand::thread_rng().gen::<u32>())
}

/// Kis véletlen döntés (legalább 0,8 fok, hogy látszódjon): a valóságban sem áll egyik sem teljesen egyenesen.
pub fn natural_tilt(limit: f64) -> f64 {
    let mut r = rand::thread_rng();
    let v = r.gen_range(0.8..limit);
    round1(if r.gen_bool(0.5) { v } else { -v })
}
