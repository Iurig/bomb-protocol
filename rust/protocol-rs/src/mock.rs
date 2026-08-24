//! Test doubles, mirroring `test/mocks/`. Host-only (`std` feature).

use crate::clock::Clock;
use crate::messages::MacAddress;
use crate::transport::{Frame, Transport};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

#[derive(Default)]
pub struct MockClock {
    time_ms: u64,
}

impl MockClock {
    pub fn new() -> Self {
        Self { time_ms: 0 }
    }
    pub fn set_time(&mut self, t: u64) {
        self.time_ms = t;
    }
}

impl Clock for MockClock {
    fn millis(&self) -> u64 {
        self.time_ms
    }
}

/// Everything every mock transport sent, for assertions.
/// `to` is `None` for broadcasts.
pub struct SentFrame {
    pub from: MacAddress,
    pub to: Option<MacAddress>,
    pub bytes: Vec<u8>,
}

#[derive(Default)]
pub struct Bus {
    queues: HashMap<MacAddress, VecDeque<Frame>>,
    pub log: Vec<SentFrame>,
}

pub type SharedBus = Rc<RefCell<Bus>>;

pub fn new_bus() -> SharedBus {
    Rc::new(RefCell::new(Bus::default()))
}

/// Drops a module off the bus, standing in for the C++ test deleting a
/// transport to simulate a module going out of range.
pub fn disconnect(bus: &SharedBus, mac: MacAddress) {
    bus.borrow_mut().queues.remove(&mac);
}

/// Counts frames of a given message type in the log.
pub fn count_type(bus: &SharedBus, ty: u8) -> usize {
    bus.borrow().log.iter().filter(|f| f.bytes.first() == Some(&ty)).count()
}

pub struct MockTransport {
    mac: MacAddress,
    bus: SharedBus,
}

impl MockTransport {
    pub fn new(mac: MacAddress, bus: &SharedBus) -> Self {
        Self { mac, bus: Rc::clone(bus) }
    }
}

impl Transport for MockTransport {
    fn init(&mut self) -> bool {
        self.bus.borrow_mut().queues.entry(self.mac).or_default();
        true
    }

    fn send(&mut self, mac: MacAddress, data: &[u8]) -> bool {
        let mut bus = self.bus.borrow_mut();
        bus.log.push(SentFrame { from: self.mac, to: Some(mac), bytes: data.to_vec() });
        match bus.queues.get_mut(&mac) {
            Some(q) => {
                q.push_back(Frame::new(self.mac, data));
                true
            }
            None => false,
        }
    }

    fn broadcast(&mut self, data: &[u8]) -> bool {
        let mut bus = self.bus.borrow_mut();
        bus.log.push(SentFrame { from: self.mac, to: None, bytes: data.to_vec() });
        let me = self.mac;
        for (mac, q) in bus.queues.iter_mut() {
            if *mac != me {
                q.push_back(Frame::new(me, data));
            }
        }
        true
    }

    fn add_peer(&mut self, _mac: MacAddress) -> bool {
        true
    }

    fn receive(&mut self) -> Option<Frame> {
        self.bus.borrow_mut().queues.get_mut(&self.mac).and_then(|q| q.pop_front())
    }
}
