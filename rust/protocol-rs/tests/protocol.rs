//! Port of bomb-protocol's Unity test suite.
//!
//! One structural difference from the C++ tests: `MockTransport` there delivers
//! synchronously inside `send()`, so a receiver's callback runs during the
//! sender's call. Real ESP-NOW delivers from the WiFi task, so that never
//! happens on hardware. Here delivery is queued and each module processes its
//! inbox on its own `tick()`, which means the tests must tick each participant
//! explicitly. That is closer to how the firmware actually behaves.

use protocol_rs::bomb_timer::{get_remaining_time_string, BombTimer};
use protocol_rs::dispatcher::{decode, encode, Message};
use protocol_rs::main_protocol::{MainEvent, MainModuleProtocol, MainModuleState, HEARTBEAT_TIMER_MS};
use protocol_rs::messages::*;
use protocol_rs::mock::{count_type, disconnect, new_bus, MockClock, MockTransport};
use protocol_rs::transport::{Transport, MAX_FRAME};
use protocol_rs::worker_protocol::{WorkerModuleProtocol, WorkerModuleState};

fn identity(kind: ModuleType) -> ModuleIdentity {
    ModuleIdentity::new(
        kind,
        b"unknown",
        ManualVersion { major: 0, minor: 0, patch: 0 },
        SuggestedDurations { easy_seconds: 0, hard_seconds: 0 },
    )
}

// ---------------------------------------------------------------- dispatcher

#[test]
fn send_and_receive() {
    let bus = new_bus();
    let mac_a: MacAddress = [1, 2, 3, 4, 5, 6];
    let mac_b: MacAddress = [6, 5, 4, 3, 2, 1];

    let mut ta = MockTransport::new(mac_a, &bus);
    let mut tb = MockTransport::new(mac_b, &bus);
    assert!(ta.init());
    assert!(tb.init());

    let mut buf = [0u8; MAX_FRAME];
    let n = encode(MessageType::BombInfoRequest, &BombInfoRequest::default(), &mut buf);
    assert!(ta.send(mac_b, &buf[..n]));

    let frame = tb.receive().expect("frame should have been delivered");
    assert_eq!(frame.mac, mac_a);
    assert!(matches!(decode(frame.payload()), Some(Message::BombInfoRequest(_))));
}

#[test]
fn unknown_message_ignored() {
    let bus = new_bus();
    let mac_a: MacAddress = [1, 2, 3, 4, 5, 6];
    let mac_b: MacAddress = [6, 5, 4, 3, 2, 1];

    let mut ta = MockTransport::new(mac_a, &bus);
    let mut tb = MockTransport::new(mac_b, &bus);
    ta.init();
    tb.init();

    ta.send(mac_b, &[0xFF, 0x00]);
    let frame = tb.receive().unwrap();
    assert!(decode(frame.payload()).is_none());
}

#[test]
fn short_frame_is_rejected_rather_than_read_out_of_bounds() {
    // Not in the C++ suite: `decodeAs` there ignores `len` and memcpy's
    // sizeof(T) regardless, so a truncated HeartbeatAck reads ~76 bytes past
    // the packet. This asserts the Rust port refuses instead.
    let truncated = [MessageType::HeartbeatAck as u8, 0x01, 0x02, 0x03];
    assert!(decode(&truncated).is_none());
}

// --------------------------------------------------------------- bomb timer

#[test]
fn remaining_time_string() {
    let cases: [(u64, u64, bool, &str); 5] = [
        (0, 1000, false, "00:01"),
        (1000, 1000, true, "00.00"),
        (0, 60000, true, "01:00"),
        (0, 1000, true, "01.00"),
        (0, 1599, true, "01.59"),
    ];
    for (elapsed, duration, show_millis, expected) in cases {
        assert_eq!(
            get_remaining_time_string(elapsed, duration, show_millis).as_str(),
            expected,
            "elapsed={elapsed} duration={duration} show_millis={show_millis}"
        );
    }
}

#[test]
fn get_time_string() {
    let mut c = MockClock::new();
    let mut timer = BombTimer::new();
    timer.set_duration(10000);
    c.set_time(0);
    timer.start(&c);
    timer.update(&c, 0);

    c.set_time(5000);
    timer.update(&c, 0);

    assert_eq!(timer.get_time_string(false).as_str(), "00:05");
}

#[test]
fn get_time_to_start_string() {
    let mut c = MockClock::new();
    let timer = BombTimer::new();
    c.set_time(0);
    assert_eq!(timer.get_time_to_start_string(&c, 5555).as_str(), "05.55");
}

// ----------------------------------------------------------------- protocol

#[test]
fn main_module_starts_in_discovery() {
    let bus = new_bus();
    let c = MockClock::new();
    let m = MainModuleProtocol::new(MockTransport::new([1, 2, 3, 4, 5, 6], &bus), &c);
    assert_eq!(m.get_state(), MainModuleState::Discovery);
}

#[test]
fn heartbeat_on_discovery() {
    let bus = new_bus();
    let mut c = MockClock::new();
    let mac_a: MacAddress = [1, 2, 3, 4, 5, 6];
    let mac_b: MacAddress = [6, 5, 4, 3, 2, 1];

    let mut m = MainModuleProtocol::new(MockTransport::new(mac_a, &bus), &c);
    let mut w = WorkerModuleProtocol::new(
        MockTransport::new(mac_b, &bus),
        &c,
        identity(ModuleType::Puzzle),
    );
    m.init();
    w.init();

    let expected = 3;
    m.tick(&c);
    w.tick(&c);
    for i in 1..=expected {
        c.set_time(i * HEARTBEAT_TIMER_MS - 1);
        m.tick(&c);
        w.tick(&c);
    }
    m.tick(&c);

    assert_eq!(count_type(&bus, MessageType::Heartbeat as u8), expected as usize);
    assert_eq!(count_type(&bus, MessageType::HeartbeatAck as u8), expected as usize);

    assert_eq!(m.connected_module_count(), 1);
    let info = m.connected_modules().next().unwrap();
    assert_eq!(info.kind, ModuleType::Puzzle);
    assert_eq!(&info.repo[..7], b"unknown");
    assert_eq!(info.manual_version.major, 0);
    assert_eq!(info.manual_version.minor, 0);
    assert_eq!(info.manual_version.patch, 0);
    assert_eq!(info.suggested_durations.easy_seconds, 0);
    assert_eq!(info.suggested_durations.hard_seconds, 0);
}

#[test]
fn state_lifecycle() {
    let bus = new_bus();
    let mut c = MockClock::new();
    let (mac_a, mac_b, mac_c, mac_d): (MacAddress, MacAddress, MacAddress, MacAddress) =
        ([1, 2, 3, 4, 5, 6], [6, 5, 4, 3, 2, 1], [4, 5, 6, 1, 2, 3], [3, 2, 1, 6, 5, 4]);

    let mut m = MainModuleProtocol::new(MockTransport::new(mac_a, &bus), &c);
    let mut p1 = WorkerModuleProtocol::new(MockTransport::new(mac_b, &bus), &c, identity(ModuleType::Puzzle));
    let mut p2 = WorkerModuleProtocol::new(MockTransport::new(mac_c, &bus), &c, identity(ModuleType::Puzzle));
    let mut p3 = WorkerModuleProtocol::new(MockTransport::new(mac_d, &bus), &c, identity(ModuleType::Needy));
    m.init();
    p1.init();
    p2.init();
    p3.init();

    let mut strikes = 0;
    let mut failed = false;
    macro_rules! drain {
        () => {
            while let Some(e) = m.poll_event() {
                match e {
                    MainEvent::Strike => strikes += 1,
                    MainEvent::Fail => failed = true,
                }
            }
        };
    }

    m.set_manual_code(1234);

    assert_eq!(m.get_state(), MainModuleState::Discovery);
    assert_eq!(p1.get_state(), WorkerModuleState::Discovery);
    assert_eq!(p2.get_state(), WorkerModuleState::Discovery);
    assert_eq!(p3.get_state(), WorkerModuleState::Discovery);

    c.set_time(HEARTBEAT_TIMER_MS);
    m.tick(&c);
    p1.tick(&c);
    p2.tick(&c);
    p3.tick(&c);
    m.tick(&c); // main consumes the acks at t=100, as the C++ mock does synchronously

    assert_eq!(m.get_state(), MainModuleState::Discovery);
    assert_eq!(p1.get_state(), WorkerModuleState::Connected);
    assert_eq!(p2.get_state(), WorkerModuleState::Connected);
    assert_eq!(p3.get_state(), WorkerModuleState::Connected);

    // p3 goes out of range
    disconnect(&bus, mac_d);
    c.set_time(5000);
    p3.tick(&c);
    assert_eq!(p3.get_state(), WorkerModuleState::Discovery);

    m.tick(&c); // heartbeat-ack timeout sweeps every module (last answer was t=100)
    m.start(&c, 3);
    c.set_time(7000);
    m.tick(&c);
    p1.tick(&c);
    p2.tick(&c);

    assert_eq!(m.get_state(), MainModuleState::OnStartCountdown);
    assert_eq!(p1.get_state(), WorkerModuleState::Connected);
    assert_eq!(p2.get_state(), WorkerModuleState::Connected);

    c.set_time(10000);
    m.tick(&c);
    p1.tick(&c);
    p2.tick(&c);

    assert_eq!(m.get_state(), MainModuleState::Started);
    assert_eq!(p1.get_state(), WorkerModuleState::Started);
    assert_eq!(p2.get_state(), WorkerModuleState::Started);

    p1.solve(&c);
    assert_eq!(p1.get_state(), WorkerModuleState::Solved);
    p1.tick(&c);
    m.tick(&c);
    p1.tick(&c); // consume the ack so the attempt is not resent
    drain!();
    assert_eq!(strikes, 0);

    p2.strike(&c);
    p2.tick(&c);
    m.tick(&c);
    p2.tick(&c);
    drain!();
    assert_eq!(strikes, 1);

    c.set_time(20000);

    assert!(!failed);
    p1.fail(&c); // p1 is Solved, not Started, so this is a no-op
    p1.tick(&c);
    m.tick(&c);
    drain!();
    assert!(!failed);

    p2.fail(&c);
    p2.tick(&c);
    m.tick(&c);
    drain!();
    assert!(failed);

    assert_eq!(m.get_state(), MainModuleState::Stopped);
    assert_eq!(p1.get_state(), WorkerModuleState::Solved);
    assert_eq!(p2.get_state(), WorkerModuleState::Started);

    m.tick(&c);
    p1.tick(&c);
    p2.tick(&c);

    assert_eq!(m.get_state(), MainModuleState::Stopped);
    assert_eq!(p1.get_state(), WorkerModuleState::Solved);
    assert_eq!(p2.get_state(), WorkerModuleState::Stopped);

    m.reset(&c);
    m.tick(&c);
    p1.tick(&c);
    p2.tick(&c);

    assert_eq!(m.get_state(), MainModuleState::Discovery);
    assert_eq!(p1.get_state(), WorkerModuleState::Connected);
    assert_eq!(p2.get_state(), WorkerModuleState::Connected);

    // Solve attempts are resent until acked, so a missed ack would show up here
    // as a duplicate strike.
    assert_eq!(strikes, 1);
    assert!(failed);
}

#[test]
fn stops_when_all_puzzles_are_solved() {
    let bus = new_bus();
    let mut c = MockClock::new();
    let mut m = MainModuleProtocol::new(MockTransport::new([1, 2, 3, 4, 5, 6], &bus), &c);
    let mut p1 = WorkerModuleProtocol::new(MockTransport::new([6, 5, 4, 3, 2, 1], &bus), &c, identity(ModuleType::Puzzle));
    let mut p2 = WorkerModuleProtocol::new(MockTransport::new([4, 5, 6, 1, 2, 3], &bus), &c, identity(ModuleType::Puzzle));
    let mut p3 = WorkerModuleProtocol::new(MockTransport::new([3, 2, 1, 6, 5, 4], &bus), &c, identity(ModuleType::Needy));
    m.init();
    p1.init();
    p2.init();
    p3.init();

    c.set_time(HEARTBEAT_TIMER_MS);
    m.tick(&c);
    p1.tick(&c);
    p2.tick(&c);
    p3.tick(&c);
    m.tick(&c);

    assert_eq!(p1.get_state(), WorkerModuleState::Connected);
    assert_eq!(p2.get_state(), WorkerModuleState::Connected);
    assert_eq!(p3.get_state(), WorkerModuleState::Connected);
    assert_eq!(m.connected_module_count(), 3);

    m.start(&c, 3);
    c.set_time(5000);
    m.tick(&c);
    assert_eq!(m.get_state(), MainModuleState::Started);

    p1.solve(&c);
    p2.solve(&c);
    p1.tick(&c);
    p2.tick(&c);
    m.tick(&c);

    // p3 is Needy, so it does not gate completion.
    assert_eq!(m.get_state(), MainModuleState::Stopped);
}
