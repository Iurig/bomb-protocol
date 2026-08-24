//! Port of `clock/timer.{h,cpp}`.

use crate::clock::Clock;

pub struct Timer {
    delay_ms: u64,
    last_successful_check: u64,
    should_trigger: bool,
    started: bool,
}

impl Timer {
    pub fn new() -> Self {
        Self { delay_ms: 0, last_successful_check: 0, should_trigger: false, started: false }
    }

    pub fn start(&mut self, clock: &impl Clock, ms: u64, trigger_immediately: bool) {
        self.last_successful_check = clock.millis();
        self.delay_ms = ms;
        self.started = true;
        self.should_trigger = trigger_immediately;
    }

    pub fn stop(&mut self) {
        self.started = false;
    }

    pub fn running(&self) -> bool {
        self.started
    }

    pub fn check(&mut self, clock: &impl Clock) -> bool {
        if !self.started {
            return false;
        }
        let now = clock.millis();
        if now < self.last_successful_check + self.delay_ms && !self.should_trigger {
            return false;
        }
        self.should_trigger = false;
        self.last_successful_check = now;
        true
    }

    /// Matches the C++, which returns `(unsigned long)-1` when stopped.
    pub fn time_to_next_trigger(&self, clock: &impl Clock) -> u64 {
        if !self.started {
            return u64::MAX;
        }
        if self.should_trigger {
            return 0;
        }
        (self.last_successful_check + self.delay_ms).saturating_sub(clock.millis())
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}
