//! Port of `utils/status_light.{h,cpp}`.

use esp_hal::gpio::{Level, Output};
use protocol_rs::clock::Clock;
use protocol_rs::timer::Timer;

pub const STRIKE_BLINK_DURATION_MS: u64 = 1000;
pub const CONNECTING_BLINK_DURATION_MS: u64 = 1000;
pub const OTA_BLINK_DURATION_MS: u64 = 250;

/// Whether the LED's common pin sits at Vcc or ground. Common anode means the
/// GPIO sinks, so the level has to be inverted.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatusLightType {
    CommonAnode,
    CommonCathode,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatusLightState {
    Ota,
    Connecting,
    Connected,
    Idle,
    Solved,
    Strike,
}

pub struct StatusLight<'d> {
    red: Output<'d>,
    green: Output<'d>,
    state: StatusLightState,
    connecting_blink_timer: Timer,
    ota_blink_timer: Timer,
    strike_timer: Timer,
    blink_state: bool,
    invert: bool,
}

impl<'d> StatusLight<'d> {
    pub fn new(
        red: Output<'d>,
        green: Output<'d>,
        clock: &impl Clock,
        kind: StatusLightType,
    ) -> Self {
        let mut light = Self {
            red,
            green,
            state: StatusLightState::Connecting,
            connecting_blink_timer: Timer::new(),
            ota_blink_timer: Timer::new(),
            strike_timer: Timer::new(),
            blink_state: false,
            invert: kind == StatusLightType::CommonAnode,
        };
        light.connecting_blink_timer.start(clock, CONNECTING_BLINK_DURATION_MS, false);
        light.ota_blink_timer.start(clock, OTA_BLINK_DURATION_MS, false);
        light
    }

    fn level(&self, on: bool) -> Level {
        let on = if self.invert { !on } else { on };
        if on { Level::High } else { Level::Low }
    }

    fn write(&mut self, red: bool, green: bool) {
        let r = self.level(red);
        let g = self.level(green);
        self.red.set_level(r);
        self.green.set_level(g);
    }

    pub fn update(&mut self, clock: &impl Clock) {
        match self.state {
            StatusLightState::Connecting => {
                if self.connecting_blink_timer.check(clock) {
                    self.blink_state = !self.blink_state;
                }
                let b = self.blink_state;
                self.write(b, b);
            }
            StatusLightState::Ota => {
                if self.ota_blink_timer.check(clock) {
                    self.blink_state = !self.blink_state;
                }
                let b = self.blink_state;
                self.write(false, b);
            }
            StatusLightState::Connected => self.write(true, true),
            StatusLightState::Idle => self.write(false, false),
            StatusLightState::Solved => self.write(false, true),
            StatusLightState::Strike => {
                self.write(true, false);
                if self.strike_timer.check(clock) {
                    self.set_state(clock, StatusLightState::Idle);
                }
            }
        }
    }

    pub fn set_state(&mut self, clock: &impl Clock, state: StatusLightState) {
        self.state = state;
        if state == StatusLightState::Strike {
            self.strike_timer.start(clock, STRIKE_BLINK_DURATION_MS, false);
        }
    }

    pub fn get_state(&self) -> StatusLightState {
        self.state
    }
}
