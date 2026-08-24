//! Port of `utils/debouncer.{h,cpp}`.

use esp_hal::gpio::Input;
use protocol_rs::clock::Clock;

pub const DEBOUNCE_TIME_MS: u64 = 50;

pub struct Debouncer<'d> {
    pin: Input<'d>,
    state: bool,
    last_state: bool,
    last_debounce_time: u64,
}

impl<'d> Debouncer<'d> {
    pub fn new(pin: Input<'d>) -> Self {
        Self { pin, state: false, last_state: false, last_debounce_time: 0 }
    }

    pub fn update(&mut self, clock: &impl Clock) {
        let pressed = self.pin.is_high();
        let now = clock.millis();
        if pressed != self.last_state {
            self.last_debounce_time = now;
        }
        if now - self.last_debounce_time > DEBOUNCE_TIME_MS {
            self.state = pressed;
        }
        self.last_state = pressed;
    }

    pub fn get_state(&self) -> bool {
        self.state
    }
}
