//! A gép feloldásának és az alvásból ébredésnek a felismerése rendszeres mintákból.

pub struct ResumeDetector {
    last: f64,
    locked: bool,
}

/// Ennyivel hosszabb szünet két minta között azt jelenti, hogy aludt a gép.
const SLEEP_GAP: f64 = 20.0;

impl ResumeDetector {
    pub fn new(wall: f64, locked: bool) -> Self {
        Self { last: wall, locked }
    }

    /// Igaz, ha az előző minta óta feloldották vagy felébredt a gép (és most nincs zárolva).
    pub fn step(&mut self, wall: f64, locked: bool) -> bool {
        let slept = wall - self.last > SLEEP_GAP;
        let unlocked = self.locked && !locked;
        self.last = wall;
        self.locked = locked;
        unlocked || (slept && !locked)
    }
}
