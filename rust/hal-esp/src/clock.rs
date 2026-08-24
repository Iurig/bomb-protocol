//! Port of `clock/arduino.h`.

use protocol_rs::clock::Clock;

/// Millisecond clock from esp-hal's monotonic timer.
///
/// The C++ returns Arduino's `millis()`, an `unsigned long` that is 32-bit on
/// Xtensa and wraps after about 49 days. This is 64-bit and does not.
pub struct HalClock;

impl Clock for HalClock {
    fn millis(&self) -> u64 {
        esp_hal::time::Instant::now().duration_since_epoch().as_millis()
    }
}
