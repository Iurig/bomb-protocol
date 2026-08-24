//! The two parts of bomb-protocol's hardware tier that do not fit on bare metal.
//!
//! `hal-esp` covers the ESP-NOW transport, the clock and the GPIO peripherals on
//! `esp-hal`, with no ESP-IDF underneath. It stops at these two:
//!
//! - **OTA** wants NVS, a Wi-Fi driver, an HTTP server and an OTA partition
//!   writer. On ESP-IDF those are four library calls; on bare metal all four
//!   would have to be built starting from a TCP stack.
//! - **The BLE config server** wants a GATT stack. `esp-radio` can do BLE, but
//!   the C++ uses NimBLE and `esp32-nimble` is the same stack with the same
//!   semantics, so the port stays a port rather than becoming a rewrite.
//!
//! Both use Rust `std`, which on this target is provided by ESP-IDF's newlib
//! and pthreads. That is the trade: these two land cheaply here and expensively
//! on `esp-hal`.

pub mod ble;
pub mod ota;

pub use ble::{BleConfigServer, Config as BleConfig, SharedConfig};
pub use ota::Ota;
