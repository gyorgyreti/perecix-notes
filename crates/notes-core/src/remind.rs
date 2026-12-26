//! Reminders. A time is the wall clock's, without a time zone ("2026-12-28T09:00"): it means nine o'clock wherever the
//! machine is, and a repeated one stays at nine when the clocks change.

use chrono::{Datelike, Days, Local, Months, NaiveDate, NaiveDateTime, TimeZone, Weekday};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const FORMAT: &str = "%Y-%m-%dT%H:%M";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Day,
    /// Monday to Friday; `every` does not count.
    Weekday,
    Week,
    Month,
    Year,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Repeat {
    pub unit: Unit,
    pub every: u32,
    /// The first time: every later one is counted from this, so the 31st does not become the 28th after a February.
    pub from: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Remind {
    pub at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    /// Put off until this; the repetition goes on by `at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub later: Option<String>,
}

pub fn parse_time(s: &str) -> Option<NaiveDateTime> {
    let t = NaiveDateTime::parse_from_str(s, FORMAT).ok()?;
    (1970..=9999).contains(&t.year()).then_some(t)
}

fn text(t: NaiveDateTime) -> String {
    t.format(FORMAT).to_string()
}

/// The wall clock of this machine.
pub fn local_now() -> NaiveDateTime {
    Local::now().naive_local()
}

/// The moment of a wall clock time on this machine, in milliseconds; one skipped by the change of the clocks is an hour later.
pub fn epoch_ms(t: NaiveDateTime) -> i64 {
    let at = |t: NaiveDateTime| Local.from_local_datetime(&t).earliest();
    at(t).or_else(|| at(t + chrono::Duration::hours(1))).map(|d| d.timestamp_millis()).unwrap_or_else(|| t.and_utc().timestamp_millis())
}

impl Repeat {
    /// The first time after `now`.
    fn next(&self, now: NaiveDateTime) -> Option<NaiveDateTime> {
        let from = parse_time(&self.from)?;
        let every = self.every.max(1);
        let date = |d: NaiveDate| d.and_time(from.time());
        match self.unit {
            Unit::Day | Unit::Weekday | Unit::Week => {
                let step = match self.unit {
                    Unit::Day => every as u64,
                    Unit::Week => every as u64 * 7,
                    _ => 1,
                };
                let passed = (now - from).num_days().max(0) as u64;
                let mut d = from.date().checked_add_days(Days::new(passed / step * step))?;
                while date(d) <= now || self.unit == Unit::Weekday && matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
                    d = d.checked_add_days(Days::new(step))?;
                }
                Some(date(d))
            }
            Unit::Month | Unit::Year => {
                let step = if self.unit == Unit::Year { every.checked_mul(12)? } else { every };
                (0..12_000).map_while(|k: u32| from.date().checked_add_months(Months::new(step.checked_mul(k)?))).map(date).find(|t| *t > now)
            }
        }
    }
}

impl Remind {
    /// Only what can be understood; `None`: this is no reminder.
    pub fn clean(v: &Value) -> Option<Self> {
        let time = |v: Option<&Value>| v.and_then(Value::as_str).and_then(parse_time).map(text);
        let at = time(v.get("at"))?;
        let repeat = v.get("repeat").filter(|r| r.is_object()).and_then(|r| {
            let unit = serde_json::from_value(r.get("unit")?.clone()).ok()?;
            let every = r.get("every").and_then(Value::as_u64).unwrap_or(1).clamp(1, 999) as u32;
            Some(Repeat { unit, every, from: time(r.get("from")).unwrap_or_else(|| at.clone()) })
        });
        Some(Self { at, repeat, later: time(v.get("later")) })
    }

    /// When it speaks next.
    pub fn time(&self) -> Option<NaiveDateTime> {
        parse_time(self.later.as_ref().unwrap_or(&self.at))
    }

    pub fn is_due(&self, now: NaiveDateTime) -> bool {
        self.time().is_some_and(|t| t <= now)
    }

    /// The same reminder at its next time, if it is a repeated one.
    pub fn next(&self, now: NaiveDateTime) -> Option<Self> {
        let at = self.repeat.as_ref()?.next(now)?;
        Some(Self { at: text(at), repeat: self.repeat.clone(), later: None })
    }
}
