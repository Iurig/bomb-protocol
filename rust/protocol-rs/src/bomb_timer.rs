//! Port of `modules/bomb_timer.{h,cpp}`.

use crate::clock::Clock;

pub const ONE_SECOND: u64 = 1000;
pub const ONE_MINUTE: u64 = 60 * ONE_SECOND;
pub const SPEED_STAGES: u8 = 4;

/// Fixed 5-character clock readout, replacing the C++ `std::string`.
/// Formatted by hand rather than through `core::fmt` -- pulling in the
/// formatting machinery costs about 7 KB of flash on Xtensa.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TimeString([u8; 5]);

impl TimeString {
    fn new(a: u64, sep: u8, b: u64) -> Self {
        let two = |v: u64| -> (u8, u8) {
            let v = if v > 99 { 99 } else { v };
            (b'0' + (v / 10) as u8, b'0' + (v % 10) as u8)
        };
        let (a1, a0) = two(a);
        let (b1, b0) = two(b);
        Self([a1, a0, sep, b1, b0])
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.0).unwrap_or("??:??")
    }
}

impl core::fmt::Debug for TimeString {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

pub fn get_remaining_time_string(elapsed: u64, duration: u64, show_millis: bool) -> TimeString {
    let remaining = duration.saturating_sub(elapsed);
    let minutes = remaining / ONE_MINUTE;
    let seconds = (remaining % ONE_MINUTE) / ONE_SECOND;
    let milliseconds = (remaining % ONE_SECOND) / 10;
    if minutes == 0 && show_millis {
        TimeString::new(seconds, b'.', milliseconds)
    } else {
        TimeString::new(minutes, b':', seconds)
    }
}

pub struct BombTimer {
    timer_finished: bool,
    started: bool,
    duration: u64,
    last_elapsed_time_update: u64,
    elapsed_time_for_speed: [u64; SPEED_STAGES as usize],
}

impl BombTimer {
    pub fn new() -> Self {
        Self {
            timer_finished: false,
            started: false,
            duration: 0,
            last_elapsed_time_update: 0,
            elapsed_time_for_speed: [0; SPEED_STAGES as usize],
        }
    }

    pub fn reset(&mut self, clock: &impl Clock) {
        self.started = false;
        self.timer_finished = false;
        self.last_elapsed_time_update = clock.millis();
        self.elapsed_time_for_speed = [0; SPEED_STAGES as usize];
    }

    pub fn start(&mut self, clock: &impl Clock) {
        self.reset(clock);
        self.started = true;
    }

    pub fn stop(&mut self) {
        self.started = false;
    }

    fn get_elapsed_time(&self) -> u64 {
        let stages = SPEED_STAGES as u64;
        let mut elapsed = 0u64;
        for i in 0..stages {
            elapsed += (self.elapsed_time_for_speed[i as usize] * stages) / (stages - i);
        }
        if elapsed > self.duration {
            self.duration
        } else {
            elapsed
        }
    }

    pub fn get_speed(&self, strikes: u8) -> u8 {
        if strikes > SPEED_STAGES - 1 {
            SPEED_STAGES - 1
        } else {
            strikes
        }
    }

    pub fn set_duration(&mut self, d: u64) {
        self.duration = d;
    }

    pub fn get_duration(&self) -> u64 {
        self.duration
    }

    pub fn get_time_to_start_string(&self, clock: &impl Clock, start_time: u64) -> TimeString {
        let now = clock.millis();
        let end = if start_time > now { start_time } else { now };
        get_remaining_time_string(now, end, true)
    }

    pub fn get_time_string(&self, show_millis: bool) -> TimeString {
        get_remaining_time_string(self.get_elapsed_time(), self.duration, show_millis)
    }

    pub fn get_time_to_next_second(&self, strikes: u8) -> u64 {
        let remaining = ONE_SECOND - (self.get_elapsed_time() % ONE_SECOND);
        (remaining * (SPEED_STAGES - self.get_speed(strikes)) as u64) / SPEED_STAGES as u64
    }

    pub fn update(&mut self, clock: &impl Clock, strikes: u8) {
        if !self.started {
            return;
        }
        let now = clock.millis();
        let stage = self.get_speed(strikes) as usize;
        self.elapsed_time_for_speed[stage] += now - self.last_elapsed_time_update;
        self.last_elapsed_time_update = now;
        if self.get_elapsed_time() >= self.duration {
            self.started = false;
            self.timer_finished = true;
        }
    }

    pub fn running(&self) -> bool {
        self.started
    }

    pub fn has_timer_finished(&self) -> bool {
        self.timer_finished
    }
}

impl Default for BombTimer {
    fn default() -> Self {
        Self::new()
    }
}
