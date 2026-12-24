//! Recognises the computer being unlocked or waking up, from regular samples.

pub struct ResumeDetector {
    last: f64,
    locked: bool,
}

/// A gap this much longer between two samples means the computer was asleep.
const SLEEP_GAP: f64 = 20.0;

impl ResumeDetector {
    pub fn new(wall: f64, locked: bool) -> Self {
        Self { last: wall, locked }
    }

    /// True if the computer was unlocked or woke up since the last sample (and is not locked now).
    pub fn step(&mut self, wall: f64, locked: bool) -> bool {
        let slept = wall - self.last > SLEEP_GAP;
        let unlocked = self.locked && !locked;
        self.last = wall;
        self.locked = locked;
        unlocked || (slept && !locked)
    }
}
