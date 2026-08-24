//! C ABI around the Rust `WorkerModuleProtocol`, so the real C++
//! `MainModuleProtocol` from bomb-protocol can talk to it in one process.
//!
//! A single global instance: this exists to prove wire compatibility, not to be
//! a general-purpose binding. `no_std`, no allocator.
#![no_std]

use protocol_rs::clock::Clock;
use protocol_rs::messages::*;
use protocol_rs::transport::{Frame, Transport, MAX_FRAME};
use protocol_rs::util::FixedVec;
use protocol_rs::worker_protocol::{WorkerEvent, WorkerModuleProtocol, WorkerModuleState};

const QUEUE: usize = 16;

struct FfiClock {
    ms: u64,
}

impl Clock for FfiClock {
    fn millis(&self) -> u64 {
        self.ms
    }
}

/// Frames the C++ side has handed us, and frames we want it to deliver.
/// For outbound frames `Frame::mac` carries the *destination*.
struct FfiTransport {
    inbox: FixedVec<Frame, QUEUE>,
    outbox: FixedVec<Frame, QUEUE>,
}

impl Transport for FfiTransport {
    fn init(&mut self) -> bool {
        true
    }
    fn send(&mut self, mac: MacAddress, data: &[u8]) -> bool {
        self.outbox.push(Frame::new(mac, data))
    }
    fn broadcast(&mut self, data: &[u8]) -> bool {
        self.outbox.push(Frame::new([0xFF; 6], data))
    }
    fn add_peer(&mut self, _mac: MacAddress) -> bool {
        true
    }
    fn receive(&mut self) -> Option<Frame> {
        self.inbox.pop_front()
    }
}

struct World {
    clock: FfiClock,
    worker: WorkerModuleProtocol<FfiTransport>,
}

static mut WORLD: Option<World> = None;

#[allow(static_mut_refs)]
fn world() -> &'static mut World {
    unsafe { WORLD.as_mut().expect("bomb_worker_init not called") }
}

/// Event codes handed back through `bomb_worker_poll_event`.
pub const EV_NONE: u8 = 0;
pub const EV_MANUAL_CODE: u8 = 1;
pub const EV_START: u8 = 2;
pub const EV_STOP: u8 = 3;
pub const EV_RESET: u8 = 4;
pub const EV_BOMB_INFO: u8 = 5;

/// # Safety
/// `repo` must point to `repo_len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn bomb_worker_init(module_type: u8, repo: *const u8, repo_len: usize) {
    let kind = match module_type {
        0 => ModuleType::Main,
        1 => ModuleType::Puzzle,
        2 => ModuleType::Needy,
        _ => ModuleType::Spectator,
    };
    let repo_slice = if repo.is_null() { &[][..] } else { core::slice::from_raw_parts(repo, repo_len) };

    let clock = FfiClock { ms: 0 };
    let transport = FfiTransport { inbox: FixedVec::new(), outbox: FixedVec::new() };
    let identity = ModuleIdentity::new(
        kind,
        repo_slice,
        ManualVersion { major: 0, minor: 1, patch: 0 },
        SuggestedDurations { easy_seconds: 30, hard_seconds: 12 },
    );
    let mut worker = WorkerModuleProtocol::new(transport, &clock, identity);
    worker.init();
    WORLD = Some(World { clock, worker });
}

#[no_mangle]
pub extern "C" fn bomb_worker_set_time(ms: u64) {
    world().clock.ms = ms;
}

/// Hands the worker a frame that arrived from `mac`.
///
/// # Safety
/// `data` must point to `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn bomb_worker_inject(mac: *const u8, data: *const u8, len: usize) {
    let mut m = [0u8; 6];
    m.copy_from_slice(core::slice::from_raw_parts(mac, 6));
    let bytes = core::slice::from_raw_parts(data, len);
    let w = world();
    w.worker.transport_mut().inbox.push(Frame::new(m, bytes));
}

#[no_mangle]
pub extern "C" fn bomb_worker_tick() {
    let w = world();
    // Split the borrow: tick needs &mut worker and &clock at once.
    let clock = FfiClock { ms: w.clock.ms };
    w.worker.tick(&clock);
}

/// Pops one outbound frame. Returns its length, or 0 when the queue is empty.
/// `dest_out` receives the 6-byte destination (all 0xFF for a broadcast).
///
/// # Safety
/// `dest_out` must be writable for 6 bytes and `buf` for `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn bomb_worker_take_outgoing(
    dest_out: *mut u8,
    buf: *mut u8,
    cap: usize,
) -> usize {
    let w = world();
    match w.worker.transport_mut().outbox.pop_front() {
        None => 0,
        Some(frame) => {
            let n = if frame.len > cap { cap } else { frame.len };
            core::ptr::copy_nonoverlapping(frame.mac.as_ptr(), dest_out, 6);
            core::ptr::copy_nonoverlapping(frame.payload().as_ptr(), buf, n);
            n
        }
    }
}

#[no_mangle]
pub extern "C" fn bomb_worker_state() -> u8 {
    match world().worker.get_state() {
        WorkerModuleState::Discovery => 0,
        WorkerModuleState::Connected => 1,
        WorkerModuleState::Started => 2,
        WorkerModuleState::Solved => 3,
        WorkerModuleState::Stopped => 4,
    }
}

#[no_mangle]
pub extern "C" fn bomb_worker_solve() {
    let w = world();
    let clock = FfiClock { ms: w.clock.ms };
    w.worker.solve(&clock);
}

#[no_mangle]
pub extern "C" fn bomb_worker_strike() {
    let w = world();
    let clock = FfiClock { ms: w.clock.ms };
    w.worker.strike(&clock);
}

/// Pops one event. Returns an `EV_*` code; `out_u16` receives the manual code
/// for `EV_MANUAL_CODE`.
///
/// # Safety
/// `out_u16` must be writable.
#[no_mangle]
pub unsafe extern "C" fn bomb_worker_poll_event(out_u16: *mut u16) -> u8 {
    match world().worker.poll_event() {
        None => EV_NONE,
        Some(WorkerEvent::ManualCode(c)) => {
            if !out_u16.is_null() {
                *out_u16 = c;
            }
            EV_MANUAL_CODE
        }
        Some(WorkerEvent::Start) => EV_START,
        Some(WorkerEvent::Stop) => EV_STOP,
        Some(WorkerEvent::Reset) => EV_RESET,
        Some(WorkerEvent::BombInfo(_)) => EV_BOMB_INFO,
    }
}

#[no_mangle]
pub extern "C" fn bomb_worker_max_frame() -> usize {
    MAX_FRAME
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn rust_eh_personality() {}
