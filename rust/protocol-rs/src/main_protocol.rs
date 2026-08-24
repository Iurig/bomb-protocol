//! Port of `protocol/main_module_protocol.{h,cpp}`.

use crate::clock::Clock;
use crate::dispatcher::{decode, encode, Message};
use crate::messages::*;
use crate::timer::Timer;
use crate::transport::{Transport, MAX_FRAME};
use crate::util::FixedVec;

pub const MAX_MODULES: usize = 15;
pub const HEARTBEAT_TIMER_MS: u64 = 100;
pub const STATE_PING_TIMER_MS: u64 = 100;
pub const HEARTBEAT_ACK_TIMEOUT_MS: u64 = 1000;

const MAX_EVENTS: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MainModuleState {
    Discovery,
    OnStartCountdown,
    Started,
    Stopped,
}

#[derive(Clone, Copy)]
pub enum MainEvent {
    Strike,
    Fail,
}

#[derive(Clone, Copy)]
pub struct WorkerModuleData {
    pub mac: MacAddress,
    pub info: ModuleIdentity,
    pub solved: bool,
    pub last_heartbeat_answer: u64,
}

pub struct MainModuleProtocol<T: Transport> {
    transport: T,
    state: MainModuleState,

    heartbeat_timer: Timer,
    state_ping_timer: Timer,
    start_countdown_timer: Timer,

    worker_modules: FixedVec<WorkerModuleData, MAX_MODULES>,
    events: FixedVec<MainEvent, MAX_EVENTS>,

    /// The C++ pulls these through `std::function` fetchers owned by MainModule.
    /// Plain setters carry the same information without the self-reference.
    manual_code: u16,
    bomb_info: BombInfo,
}

impl<T: Transport> MainModuleProtocol<T> {
    pub fn new(transport: T, clock: &impl Clock) -> Self {
        let mut p = Self {
            transport,
            state: MainModuleState::Discovery,
            heartbeat_timer: Timer::new(),
            state_ping_timer: Timer::new(),
            start_countdown_timer: Timer::new(),
            worker_modules: FixedVec::new(),
            events: FixedVec::new(),
            manual_code: 0,
            bomb_info: BombInfo {
                time: [0; 6],
                strikes: 0,
                max_strikes: 0,
                total_puzzle_modules: 0,
                solved_puzzle_modules: 0,
                total_needy_modules: 0,
            },
        };
        p.heartbeat_timer.start(clock, HEARTBEAT_TIMER_MS, true);
        p
    }

    pub fn init(&mut self) -> bool {
        self.transport.init()
    }

    pub fn get_state(&self) -> MainModuleState {
        self.state
    }

    pub fn poll_event(&mut self) -> Option<MainEvent> {
        self.events.pop_front()
    }

    pub fn set_manual_code(&mut self, code: u16) {
        self.manual_code = code;
    }

    pub fn set_bomb_info(&mut self, info: BombInfo) {
        self.bomb_info = info;
    }

    pub fn tick(&mut self, clock: &impl Clock) {
        while let Some(frame) = self.transport.receive() {
            if let Some(msg) = decode(frame.payload()) {
                self.handle(clock, msg, frame.mac);
            }
        }

        if self.heartbeat_timer.check(clock) {
            self.broadcast(MessageType::Heartbeat, &Heartbeat::default());
            self.remove_timed_out_modules(clock);
        }
        if self.start_countdown_timer.check(clock) {
            self.state = MainModuleState::Started;
            self.start_countdown_timer.stop();
            self.state_ping_timer.start(clock, STATE_PING_TIMER_MS, true);
        }
        if self.state_ping_timer.check(clock) {
            let code = self.manual_code;
            match self.state {
                MainModuleState::OnStartCountdown => {
                    self.broadcast(MessageType::Starting, &Starting { manual_code: code })
                }
                MainModuleState::Started => {
                    self.broadcast(MessageType::Start, &Start { manual_code: code })
                }
                MainModuleState::Stopped => self.broadcast(MessageType::Stop, &Stop::default()),
                // C++ has no Discovery case in the switch, so nothing is sent.
                MainModuleState::Discovery => false,
            };
        }
    }

    fn handle(&mut self, clock: &impl Clock, msg: Message, mac: MacAddress) {
        match msg {
            Message::HeartbeatAck(ack) => self.on_heartbeat_ack(clock, ack, mac),
            Message::SolveAttempt(sa) => self.on_solve_attempt(clock, sa, mac),
            Message::BombInfoRequest(_) => self.on_bomb_info_request(mac),
            _ => {}
        }
    }

    fn find(&self, mac: MacAddress) -> Option<usize> {
        (0..self.worker_modules.len()).find(|&i| self.worker_modules.get(i).map(|w| w.mac) == Some(mac))
    }

    fn remove_timed_out_modules(&mut self, clock: &impl Clock) {
        let now = clock.millis();
        let mut i = 0;
        while i < self.worker_modules.len() {
            let timed_out = self
                .worker_modules
                .get(i)
                .map(|w| w.last_heartbeat_answer + HEARTBEAT_ACK_TIMEOUT_MS < now)
                .unwrap_or(false);
            if timed_out {
                self.worker_modules.remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn on_heartbeat_ack(&mut self, clock: &impl Clock, ack: HeartbeatAck, mac: MacAddress) {
        if self.state != MainModuleState::Discovery {
            return;
        }
        let now = clock.millis();
        if let Some(i) = self.find(mac) {
            if let Some(w) = self.worker_modules.get_mut(i) {
                w.info = ack.info;
                w.last_heartbeat_answer = now;
            }
            return;
        }
        self.worker_modules.push(WorkerModuleData {
            mac,
            info: ack.info,
            solved: false,
            last_heartbeat_answer: now,
        });
    }

    fn on_solve_attempt(&mut self, clock: &impl Clock, sa: SolveAttempt, mac: MacAddress) {
        if self.state != MainModuleState::Started {
            return;
        }
        if sa.strike {
            self.events.push(MainEvent::Strike);
        } else if sa.fail {
            self.stop(clock);
            self.events.push(MainEvent::Fail);
        } else if let Some(i) = self.find(mac) {
            if let Some(w) = self.worker_modules.get_mut(i) {
                w.solved = true;
            }
            if self.is_solved() {
                self.stop(clock);
            }
        }
        self.send(MessageType::SolveAttemptAck, &SolveAttemptAck { key: sa.key }, mac);
    }

    fn on_bomb_info_request(&mut self, mac: MacAddress) {
        let info = self.construct_bomb_info();
        self.send(MessageType::BombInfo, &info, mac);
    }

    fn construct_bomb_info(&self) -> BombInfo {
        let mut info = self.bomb_info;
        info.total_puzzle_modules = 0;
        info.solved_puzzle_modules = 0;
        info.total_needy_modules = 0;
        for w in self.worker_modules.iter() {
            match w.info.kind {
                ModuleType::Puzzle => {
                    info.total_puzzle_modules += 1;
                    if w.solved {
                        info.solved_puzzle_modules += 1;
                    }
                }
                ModuleType::Needy => info.total_needy_modules += 1,
                _ => {}
            }
        }
        info
    }

    fn is_solved(&self) -> bool {
        !self
            .worker_modules
            .iter()
            .any(|w| w.info.kind == ModuleType::Puzzle && !w.solved)
    }

    fn send<M>(&mut self, ty: MessageType, msg: &M, mac: MacAddress) -> bool {
        let mut buf = [0u8; MAX_FRAME];
        let n = encode(ty, msg, &mut buf);
        self.transport.send(mac, &buf[..n])
    }

    fn broadcast<M>(&mut self, ty: MessageType, msg: &M) -> bool {
        let mut buf = [0u8; MAX_FRAME];
        let n = encode(ty, msg, &mut buf);
        self.transport.broadcast(&buf[..n])
    }

    pub fn start(&mut self, clock: &impl Clock, countdown_seconds: u32) {
        self.heartbeat_timer.stop();
        self.state = MainModuleState::OnStartCountdown;
        self.start_countdown_timer.start(clock, countdown_seconds as u64 * 1000, false);
        self.state_ping_timer.start(clock, STATE_PING_TIMER_MS, true);
        self.remove_timed_out_modules(clock);
        for i in 0..self.worker_modules.len() {
            if let Some(mac) = self.worker_modules.get(i).map(|w| w.mac) {
                self.transport.add_peer(mac);
            }
        }
    }

    pub fn stop(&mut self, clock: &impl Clock) {
        self.state = MainModuleState::Stopped;
        self.state_ping_timer.start(clock, STATE_PING_TIMER_MS, true);
    }

    pub fn reset(&mut self, clock: &impl Clock) {
        self.state = MainModuleState::Discovery;
        self.worker_modules.clear();
        self.state_ping_timer.stop();
        self.heartbeat_timer.start(clock, HEARTBEAT_TIMER_MS, true);
    }

    pub fn get_time_to_start(&self, clock: &impl Clock) -> u64 {
        self.start_countdown_timer.time_to_next_trigger(clock)
    }

    pub fn connected_modules(&self) -> impl Iterator<Item = &ModuleIdentity> {
        self.worker_modules.iter().map(|w| &w.info)
    }

    pub fn connected_module_count(&self) -> usize {
        self.worker_modules.len()
    }

    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }
}
