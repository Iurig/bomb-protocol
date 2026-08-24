//! Port of `protocol/worker_module_protocol.{h,cpp}`.

use crate::clock::Clock;
use crate::dispatcher::{decode, encode, Message};
use crate::messages::*;
use crate::timer::Timer;
use crate::transport::{Transport, MAX_FRAME};
use crate::util::FixedVec;

pub const HEARTBEAT_TIMEOUT_MS: u64 = 1000;
pub const SEND_SOLVE_ATTEMPTS_TIMER_MS: u64 = 100;
pub const FETCH_BOMB_INFO_TIMER_MS: u64 = 100;

const MAX_PENDING_SOLVE_ATTEMPTS: usize = 16;
const MAX_EVENTS: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkerModuleState {
    Discovery,
    Connected,
    Started,
    Solved,
    Stopped,
}

/// Replaces the C++ `std::function` callbacks. Those capture `this` from the
/// owning protocol, which is a self-reference Rust rejects; an event queue the
/// caller drains gives the same information with no borrow problems.
#[derive(Clone, Copy)]
pub enum WorkerEvent {
    ManualCode(u16),
    Start,
    Stop,
    Reset,
    BombInfo(BombInfo),
}

pub struct WorkerModuleProtocol<T: Transport> {
    transport: T,
    identity: ModuleIdentity,
    state: WorkerModuleState,
    main_module_mac: MacAddress,

    heartbeat_timeout_timer: Timer,
    send_solve_attempts_timer: Timer,
    fetch_bomb_info_timer: Timer,

    solve_attempt_key: u8,
    pending_solve_attempts: FixedVec<SolveAttempt, MAX_PENDING_SOLVE_ATTEMPTS>,
    pending_bomb_info_calls: u8,

    manual_code: u16,
    events: FixedVec<WorkerEvent, MAX_EVENTS>,
}

impl<T: Transport> WorkerModuleProtocol<T> {
    pub fn new(transport: T, clock: &impl Clock, identity: ModuleIdentity) -> Self {
        let mut p = Self {
            transport,
            identity,
            state: WorkerModuleState::Discovery,
            main_module_mac: [0; 6],
            heartbeat_timeout_timer: Timer::new(),
            send_solve_attempts_timer: Timer::new(),
            fetch_bomb_info_timer: Timer::new(),
            solve_attempt_key: 0,
            pending_solve_attempts: FixedVec::new(),
            pending_bomb_info_calls: 0,
            // C++ initialises this to -1 so the first real code always differs.
            manual_code: u16::MAX,
            events: FixedVec::new(),
        };
        p.heartbeat_timeout_timer.start(clock, HEARTBEAT_TIMEOUT_MS, false);
        p.send_solve_attempts_timer.start(clock, SEND_SOLVE_ATTEMPTS_TIMER_MS, false);
        p.fetch_bomb_info_timer.start(clock, FETCH_BOMB_INFO_TIMER_MS, false);
        p
    }

    pub fn init(&mut self) -> bool {
        self.transport.init()
    }

    pub fn get_state(&self) -> WorkerModuleState {
        self.state
    }

    pub fn poll_event(&mut self) -> Option<WorkerEvent> {
        self.events.pop_front()
    }

    pub fn tick(&mut self, clock: &impl Clock) {
        while let Some(frame) = self.transport.receive() {
            if let Some(msg) = decode(frame.payload()) {
                self.handle(clock, msg, frame.mac);
            }
        }

        if self.state == WorkerModuleState::Connected && self.heartbeat_timeout_timer.check(clock) {
            self.state = WorkerModuleState::Discovery;
            self.heartbeat_timeout_timer.stop();
        }
        if self.send_solve_attempts_timer.check(clock) {
            self.send_pending_solve_attempts();
        }
        if self.fetch_bomb_info_timer.check(clock) {
            self.fetch_bomb_info();
        }
    }

    fn handle(&mut self, clock: &impl Clock, msg: Message, mac: MacAddress) {
        match msg {
            Message::Heartbeat(_) => self.on_heartbeat(clock, mac),
            Message::SolveAttemptAck(ack) => self.on_solve_attempt_ack(ack),
            Message::Start(s) => self.on_start(s, mac),
            Message::Starting(s) => self.on_starting(clock, s, mac),
            Message::Stop(_) => self.on_stop(),
            Message::BombInfo(info) => self.on_bomb_info(info),
            _ => {}
        }
    }

    fn connect(&mut self, mac: MacAddress) -> bool {
        if !self.transport.add_peer(mac) {
            return false;
        }
        self.state = WorkerModuleState::Connected;
        self.main_module_mac = mac;
        true
    }

    fn on_heartbeat(&mut self, clock: &impl Clock, mac: MacAddress) {
        if self.state == WorkerModuleState::Discovery {
            self.connect(mac);
        } else if self.state != WorkerModuleState::Connected {
            self.state = WorkerModuleState::Connected;
            self.events.push(WorkerEvent::Reset);
        }
        if mac == self.main_module_mac {
            let ack = HeartbeatAck { info: self.identity };
            self.send(MessageType::HeartbeatAck, &ack, mac);
            self.heartbeat_timeout_timer.start(clock, HEARTBEAT_TIMEOUT_MS, false);
        }
    }

    fn on_solve_attempt_ack(&mut self, ack: SolveAttemptAck) {
        for i in 0..self.pending_solve_attempts.len() {
            if self.pending_solve_attempts.get(i).map(|s| s.key) == Some(ack.key) {
                self.pending_solve_attempts.remove(i);
                return;
            }
        }
    }

    fn on_start(&mut self, s: Start, mac: MacAddress) {
        // A module can go straight from discovery to started after a restart.
        if self.state == WorkerModuleState::Discovery {
            self.connect(mac);
        }
        if self.state != WorkerModuleState::Connected {
            return;
        }
        self.state = WorkerModuleState::Started;
        self.events.push(WorkerEvent::Start);
        self.update_manual_code(s.manual_code);
    }

    fn on_starting(&mut self, clock: &impl Clock, s: Starting, mac: MacAddress) {
        if mac == self.main_module_mac {
            self.heartbeat_timeout_timer.start(clock, HEARTBEAT_TIMEOUT_MS, false);
        }
        self.update_manual_code(s.manual_code);
    }

    fn on_stop(&mut self) {
        if self.state != WorkerModuleState::Started {
            return;
        }
        self.state = WorkerModuleState::Stopped;
        self.events.push(WorkerEvent::Stop);
    }

    fn on_bomb_info(&mut self, info: BombInfo) {
        if self.pending_bomb_info_calls == 0 {
            return;
        }
        self.pending_bomb_info_calls = 0;
        self.events.push(WorkerEvent::BombInfo(info));
    }

    fn update_manual_code(&mut self, code: u16) {
        if self.manual_code != code {
            self.manual_code = code;
            self.events.push(WorkerEvent::ManualCode(code));
        }
    }

    fn send<M>(&mut self, ty: MessageType, msg: &M, mac: MacAddress) -> bool {
        let mut buf = [0u8; MAX_FRAME];
        let n = encode(ty, msg, &mut buf);
        self.transport.send(mac, &buf[..n])
    }

    fn queue_solve_attempt(&mut self, clock: &impl Clock, strike: bool, fail: bool) {
        let key = self.solve_attempt_key;
        self.solve_attempt_key = self.solve_attempt_key.wrapping_add(1);
        self.pending_solve_attempts.push(SolveAttempt { key, strike, fail });
        self.send_solve_attempts_timer.start(clock, SEND_SOLVE_ATTEMPTS_TIMER_MS, true);
    }

    fn send_pending_solve_attempts(&mut self) {
        let mac = self.main_module_mac;
        let mut buf = [0u8; MAX_FRAME];
        for i in 0..self.pending_solve_attempts.len() {
            if let Some(attempt) = self.pending_solve_attempts.get(i).copied() {
                let n = encode(MessageType::SolveAttempt, &attempt, &mut buf);
                self.transport.send(mac, &buf[..n]);
            }
        }
    }

    fn fetch_bomb_info(&mut self) {
        if self.pending_bomb_info_calls == 0 {
            return;
        }
        let mac = self.main_module_mac;
        self.send(MessageType::BombInfoRequest, &BombInfoRequest::default(), mac);
    }

    pub fn solve(&mut self, clock: &impl Clock) {
        self.queue_solve_attempt(clock, false, false);
        self.state = WorkerModuleState::Solved;
    }

    pub fn strike(&mut self, clock: &impl Clock) {
        if self.state != WorkerModuleState::Started {
            return;
        }
        self.queue_solve_attempt(clock, true, false);
    }

    pub fn fail(&mut self, clock: &impl Clock) {
        if self.state != WorkerModuleState::Started {
            return;
        }
        self.queue_solve_attempt(clock, false, true);
    }

    /// Equivalent of `with_bomb_info`: requests bomb info, delivered later as a
    /// `WorkerEvent::BombInfo`.
    pub fn request_bomb_info(&mut self, clock: &impl Clock) {
        self.pending_bomb_info_calls = self.pending_bomb_info_calls.saturating_add(1);
        self.fetch_bomb_info_timer.start(clock, FETCH_BOMB_INFO_TIMER_MS, true);
    }

    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }
}
