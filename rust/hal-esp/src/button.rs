//! Port of `utils/button.{h,cpp}`.

use esp_hal::gpio::Input;
use protocol_rs::clock::Clock;

pub const DEBOUNCE_TIME_MS: u64 = 50;
pub const HOLD_TIME_MS: u64 = 1000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonState {
    Released,
    Pressed,
    Held,
}

/// A state change, `(new, previous)`, matching the C++ callback's argument
/// order. Polled rather than dispatched: the C++ `std::function` captures the
/// owner, which is the self-reference Rust rejects.
pub type StateChange = (ButtonState, ButtonState);

pub struct Button<'d> {
    pin: Input<'d>,
    last_pressed: bool,
    state: ButtonState,
    last_debounce_time: u64,
    pending: Option<StateChange>,
}

impl<'d> Button<'d> {
    pub fn new(pin: Input<'d>) -> Self {
        Self {
            pin,
            last_pressed: false,
            state: ButtonState::Released,
            last_debounce_time: 0,
            pending: None,
        }
    }

    pub fn update(&mut self, clock: &impl Clock) {
        let pressed = self.pin.is_high();
        let now = clock.millis();
        if pressed != self.last_pressed {
            self.last_debounce_time = now;
        }
        if now - self.last_debounce_time > DEBOUNCE_TIME_MS {
            let mut next = if pressed { ButtonState::Pressed } else { ButtonState::Released };
            if pressed && now - self.last_debounce_time > HOLD_TIME_MS {
                next = ButtonState::Held;
            }
            if next != self.state {
                let previous = self.state;
                self.state = next;
                self.pending = Some((next, previous));
            }
        }
        self.last_pressed = pressed;
    }

    /// Takes the last state change, if one happened since the previous call.
    pub fn poll_state_change(&mut self) -> Option<StateChange> {
        self.pending.take()
    }

    pub fn get_state(&self) -> ButtonState {
        self.state
    }
}
