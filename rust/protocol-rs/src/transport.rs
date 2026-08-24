//! Port of `transport/interface.h`.
//!
//! Deliberate deviation from the C++: `ITransport::on_receive` registers a
//! callback that the driver invokes, which in Rust forces either `Rc<RefCell<_>>`
//! throughout or unsafe self-references. Instead the transport buffers frames
//! and the protocol drains them in `tick()`.
//!
//! This is also closer to reality than the C++ test mock, which delivers
//! synchronously inside `send()`. Real ESP-NOW delivers from the WiFi task, so
//! a receiver never sees a frame during the sender's call.

use crate::messages::MacAddress;

/// ESP-NOW caps a payload at 250 bytes.
pub const MAX_FRAME: usize = 250;

#[derive(Clone, Copy)]
pub struct Frame {
    pub mac: MacAddress,
    pub data: [u8; MAX_FRAME],
    pub len: usize,
}

impl Frame {
    pub fn new(mac: MacAddress, bytes: &[u8]) -> Self {
        let mut data = [0u8; MAX_FRAME];
        let len = if bytes.len() > MAX_FRAME { MAX_FRAME } else { bytes.len() };
        data[..len].copy_from_slice(&bytes[..len]);
        Self { mac, data, len }
    }
    pub fn payload(&self) -> &[u8] {
        &self.data[..self.len]
    }
}

pub trait Transport {
    fn init(&mut self) -> bool;
    fn send(&mut self, mac: MacAddress, data: &[u8]) -> bool;
    fn broadcast(&mut self, data: &[u8]) -> bool;
    fn add_peer(&mut self, mac: MacAddress) -> bool;
    /// Next buffered inbound frame, if any.
    fn receive(&mut self) -> Option<Frame>;
}
