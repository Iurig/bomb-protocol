//! Stage 1: bomb-protocol's hardware-free core, in Rust.
//!
//! Everything here is `no_std` and allocation-free. The `std` feature exists
//! only so the crate can be host-tested and indexed by rust-analyzer; the
//! firmware build never enables it.
//!
//! Two deliberate deviations from the C++, both forced by ownership rules
//! rather than preference:
//!
//! - `ITransport::on_receive` callbacks become a buffered inbox the protocol
//!   drains in `tick()` (see `transport`).
//! - `std::function` callbacks on the protocols become event queues the caller
//!   polls (see `worker_protocol::WorkerEvent`, `main_protocol::MainEvent`).
#![cfg_attr(not(feature = "std"), no_std)]

pub mod bomb_timer;
pub mod clock;
pub mod dispatcher;
pub mod main_protocol;
pub mod messages;
pub mod timer;
pub mod transport;
pub mod util;
pub mod worker_protocol;

#[cfg(feature = "std")]
pub mod mock;

pub use clock::Clock;
pub use messages::*;
pub use transport::{Frame, Transport};
