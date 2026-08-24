//! Mirror of stage1/cpp/wire_probe.cpp. Output must match byte for byte.
use protocol_rs::*;
use std::mem::{align_of, offset_of, size_of};

fn s(name: &str, size: usize, align: usize) {
    println!("STRUCT {:<20} size={:<3} align={}", name, size, align);
}
fn f(name: &str, offset: usize) {
    println!("FIELD  {:<20} offset={}", name, offset);
}
fn frame<T>(name: &str, ty: MessageType, payload: &T) {
    let n = size_of::<T>();
    let bytes = unsafe { std::slice::from_raw_parts(payload as *const T as *const u8, n) };
    let mut out = format!("FRAME {:<18}", name);
    out.push_str(&format!(" {:02x}", ty as u8));
    for b in bytes {
        out.push_str(&format!(" {:02x}", b));
    }
    println!("{}", out);
}

macro_rules! st { ($t:ty) => { s(stringify!($t), size_of::<$t>(), align_of::<$t>()) } }
macro_rules! fl {
    ($t:ty, $f:ident) => {
        f(concat!(stringify!($t), ".", stringify!($f)), offset_of!($t, $f))
    };
}

fn main() {
    st!(ManualVersion); fl!(ManualVersion, major); fl!(ManualVersion, minor); fl!(ManualVersion, patch);
    st!(SuggestedDurations); fl!(SuggestedDurations, easy_seconds); fl!(SuggestedDurations, hard_seconds);
    st!(ModuleIdentity);
    f("ModuleIdentity.type", offset_of!(ModuleIdentity, kind));
    f("ModuleIdentity.repo", offset_of!(ModuleIdentity, repo));
    fl!(ModuleIdentity, manual_version); fl!(ModuleIdentity, suggested_durations);
    st!(BombInfo);
    fl!(BombInfo, time); fl!(BombInfo, strikes); fl!(BombInfo, max_strikes);
    fl!(BombInfo, total_puzzle_modules); fl!(BombInfo, solved_puzzle_modules); fl!(BombInfo, total_needy_modules);
    st!(BombInfoRequest);
    st!(SolveAttempt); fl!(SolveAttempt, key); fl!(SolveAttempt, strike); fl!(SolveAttempt, fail);
    st!(SolveAttemptAck); fl!(SolveAttemptAck, key);
    st!(Start); fl!(Start, manual_code);
    st!(Starting); fl!(Starting, manual_code);
    st!(Stop);
    st!(Heartbeat);
    st!(HeartbeatAck); fl!(HeartbeatAck, info);

    let mut time = [0u8; 6];
    time[..5].copy_from_slice(b"01:23");
    frame("BombInfo", MessageType::BombInfo, &BombInfo {
        time, strikes: 1, max_strikes: 3,
        total_puzzle_modules: 5, solved_puzzle_modules: 2, total_needy_modules: 1,
    });
    frame("BombInfoRequest", MessageType::BombInfoRequest, &BombInfoRequest::default());
    frame("SolveAttempt", MessageType::SolveAttempt, &SolveAttempt { key: 7, strike: true, fail: false });
    frame("SolveAttemptAck", MessageType::SolveAttemptAck, &SolveAttemptAck { key: 7 });
    frame("Start", MessageType::Start, &Start { manual_code: 0x1337 });
    frame("Starting", MessageType::Starting, &Starting { manual_code: 0x1337 });
    frame("Stop", MessageType::Stop, &Stop::default());
    frame("Heartbeat", MessageType::Heartbeat, &Heartbeat::default());

    frame("HeartbeatAck", MessageType::HeartbeatAck, &HeartbeatAck {
        info: ModuleIdentity::new(
            ModuleType::Puzzle,
            b"reinodovo-bomb/switches",
            ManualVersion { major: 0, minor: 1, patch: 0 },
            SuggestedDurations { easy_seconds: 30, hard_seconds: 12 },
        ),
    });
}
