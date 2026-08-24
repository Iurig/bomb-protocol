//! esp-hal implementations of bomb-protocol's hardware interfaces.
//!
//! This is the tier the C++ keeps behind `#ifdef ARDUINO`: the ESP-NOW
//! transport, the millisecond clock, and the peripherals in `utils/`. Built on
//! `esp-hal` and `esp-radio`, so there is no Arduino and no ESP-IDF underneath.
//!
//! Two things from `utils/` are deliberately reshaped rather than transcribed:
//! `Button`'s `std::function` callback becomes a polled event, matching how the
//! protocol port replaced its callbacks; and every peripheral takes its clock as
//! a `&impl Clock` argument rather than storing a reference, which keeps these
//! types free of lifetimes.
//!
//! Not ported: the BLE config server and OTA. See README.md.

#![no_std]

pub mod button;
pub mod clock;
pub mod debouncer;
pub mod needy_display;
pub mod status_light;

#[cfg(feature = "esp-now")]
pub mod transport;

pub use button::{Button, ButtonState};
pub use clock::HalClock;
pub use debouncer::Debouncer;
pub use needy_display::{NeedyDisplay, NeedyDisplayPins};
pub use status_light::{StatusLight, StatusLightState, StatusLightType};

#[cfg(feature = "esp-now")]
pub use transport::EspNowTransport;
