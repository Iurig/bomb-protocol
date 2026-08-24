//! Port of `clock/interface.h`.

/// Monotonic millisecond clock. `u64` rather than C++'s `unsigned long`, which
/// is 32-bit on Xtensa and wraps after ~49 days.
pub trait Clock {
    fn millis(&self) -> u64;
}
