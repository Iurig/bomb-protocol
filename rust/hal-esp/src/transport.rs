//! `Transport` over ESP-NOW, replacing `transport/esp_now.{h,cpp}`.
//!
//! The C++ registers a receive callback with the driver and fans it out through
//! a `std::function`. esp-radio's API is `receive() -> Option<ReceivedData>`,
//! which is what the `Transport` trait already expects, so this is a direct
//! mapping with no callback plumbing on either side.

use esp_radio::esp_now::{EspNow, EspNowWifiInterface, PeerInfo, BROADCAST_ADDRESS};
use protocol_rs::messages::MacAddress;
use protocol_rs::transport::{Frame, Transport};

pub struct EspNowTransport<'d> {
    radio: EspNow<'d>,
}

impl<'d> EspNowTransport<'d> {
    /// The radio is already initialised and running by the time
    /// `esp_radio::wifi::new` hands back the ESP-NOW interface.
    pub fn new(radio: EspNow<'d>) -> Self {
        Self { radio }
    }
}

impl Transport for EspNowTransport<'_> {
    fn init(&mut self) -> bool {
        true
    }

    fn send(&mut self, mac: MacAddress, data: &[u8]) -> bool {
        match self.radio.send(&mac, data) {
            Ok(waiter) => waiter.wait().is_ok(),
            Err(_) => false,
        }
    }

    fn broadcast(&mut self, data: &[u8]) -> bool {
        match self.radio.send(&BROADCAST_ADDRESS, data) {
            Ok(waiter) => waiter.wait().is_ok(),
            Err(_) => false,
        }
    }

    fn add_peer(&mut self, mac: MacAddress) -> bool {
        if self.radio.peer_exists(&mac) {
            return true;
        }
        self.radio
            .add_peer(PeerInfo {
                interface: EspNowWifiInterface::Station,
                peer_address: mac,
                lmk: None,
                channel: None,
                encrypt: false,
            })
            .is_ok()
    }

    fn receive(&mut self) -> Option<Frame> {
        self.radio.receive().map(|r| Frame::new(r.info.src_address, r.data()))
    }
}
