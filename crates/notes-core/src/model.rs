//! A note's fields, default values and the checking of values. The field names are those of the old Post-it program: this
//! way both programs can read the saved files and the `postit.json` on Drive.

use rand::Rng;
use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::remind::Remind;

pub const PALETTE: [&str; 6] = ["#fff799", "#ffb8d9", "#c2f5b5", "#b3dcff", "#ffd08a", "#dcc2ff"];
pub const DEFAULT_W: i32 = 260;
pub const DEFAULT_H: i32 = 240;
/// A folded note is this high.
pub const FOLDED_H: i32 = 40;
/// The types of a note; the standard one is "". A type of a later version is kept, and shown as a standard one.
pub const LIST: &str = "list";
pub const TIME: &str = "time";
pub const RICH: &str = "rich";
/// The most a formatted text can take, with its pictures.
const RICH_MAX: usize = 6_000_000;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Note {
    pub id: String,
    pub text: String,
    pub color: String,
    /// The note's top left corner without rotation, in logical pixels (see `geometry`).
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
    /// Last change of the content (text, done) and of the shared look, separately.
    pub updated: f64,
    pub look_updated: f64,
    /// Who changed it last (Google account).
    pub by: String,
    /// From here on they are not in the notes' file, `extras` holds them.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remind: Option<Remind>,
    #[serde(skip_serializing_if = "is_false")]
    pub folded: bool,
    /// The formatted text of a complex note: `{"doc": the editor's document, "text": what `text` was then}`. If `text` is
    /// another one, a version before 1.4 has changed it, and that counts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rich: Option<Value>,
    /// Its reminder's time has come, and it has not been answered yet.
    #[serde(skip_serializing_if = "is_false")]
    pub due: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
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
            kind: String::new(),
            remind: None,
            folded: false,
            rich: None,
            due: false,
        }
    }
}

/// A change: only the filled fields change, and they hold values already checked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Patch {
    pub text: Option<String>,
    pub done: Option<bool>,
    pub visible: Option<bool>,
    pub kind: Option<String>,
    /// `Some(None)` takes the reminder away.
    pub remind: Option<Option<Remind>>,
    pub folded: Option<bool>,
    pub rich: Option<Value>,
    pub look: Look,
}

/// The fields of the look. The place (x, y) stays separate on each computer, the rest is shared between them.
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

/// Between -180 and 180 degrees.
pub fn normalize_angle(deg: f64) -> f64 {
    round1((deg + 180.0).rem_euclid(360.0) - 180.0)
}

fn valid_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

impl Look {
    /// Takes over only the known fields, limited to a reasonable range.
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

    /// The part shared between the computers (without the place).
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

/// What a link in a note may open: nothing that would start a program or a file.
pub fn is_link(url: &str) -> bool {
    let u = url.trim().to_ascii_lowercase();
    ["https://", "http://", "mailto:", "tel:"].iter().any(|s| u.starts_with(s) && u.len() > s.len()) && !u.chars().any(char::is_control)
}

/// A formatted text that can be kept.
pub fn clean_rich(v: &Value) -> Option<Value> {
    let (doc, text) = (v.get("doc")?, v.get("text")?.as_str()?);
    let v = json!({ "doc": doc.is_object().then_some(doc)?, "text": text });
    (v.to_string().len() <= RICH_MAX).then_some(v)
}

impl Patch {
    pub fn clean(v: &Value) -> Self {
        let Some(o) = v.as_object() else { return Self::default() };
        Self {
            text: o.get("text").and_then(Value::as_str).map(String::from),
            done: o.get("done").and_then(Value::as_bool),
            visible: o.get("visible").and_then(Value::as_bool),
            kind: o.get("kind").and_then(Value::as_str).map(String::from),
            remind: match o.get("remind") {
                Some(Value::Null) => Some(None),
                v => v.and_then(Remind::clean).map(Some),
            },
            folded: o.get("folded").and_then(Value::as_bool),
            rich: o.get("rich").and_then(clean_rich),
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
        if let Some(k) = &self.kind {
            n.kind = k.clone();
        }
        if let Some(r) = &self.remind {
            n.remind = r.clone();
        }
        n.folded = self.folded.unwrap_or(n.folded);
        if self.rich.is_some() {
            n.rich = self.rich.clone();
        }
        self.look.apply(n);
    }
}

impl Note {
    /// Without what `extras` holds.
    pub fn plain(&self) -> Self {
        Self { kind: String::new(), remind: None, folded: false, rich: None, due: false, ..self.clone() }
    }

    /// Whether only its header is to be seen. While its reminder speaks, all of it is.
    pub fn is_flat(&self) -> bool {
        self.folded && !self.due
    }

    /// The paper's height as it is seen now.
    pub fn height(&self) -> i32 {
        if self.is_flat() { FOLDED_H } else { self.h }
    }

    /// Reads a saved note; what is missing or wrong gets its default value.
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

/// A small random tilt (at least 0.8 degrees, to be visible): in real life none of them is perfectly straight either.
pub fn natural_tilt(limit: f64) -> f64 {
    let mut r = rand::thread_rng();
    let v = r.gen_range(0.8..limit);
    round1(if r.gen_bool(0.5) { v } else { -v })
}
