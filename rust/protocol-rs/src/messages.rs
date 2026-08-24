//! Wire-format message types. Layout must match the C++ `protocol/messages.h`
//! byte for byte -- see the `wire_layout` assertions at the bottom.

pub const MAC_ADDRESS_SIZE: usize = 18;
pub const MODULE_REPO_MAX_LEN: usize = 64;

pub type MacAddress = [u8; 6];

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModuleType {
    Main = 0,
    Puzzle = 1,
    Needy = 2,
    Spectator = 3,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MessageType {
    Unknown = 0,
    BombInfo = 1,
    BombInfoRequest = 2,
    SolveAttempt = 3,
    SolveAttemptAck = 4,
    Start = 5,
    Starting = 6,
    Stop = 7,
    Heartbeat = 8,
    HeartbeatAck = 9,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ManualVersion {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SuggestedDurations {
    pub easy_seconds: u16,
    pub hard_seconds: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleIdentity {
    pub kind: ModuleType,
    pub repo: [u8; MODULE_REPO_MAX_LEN],
    /// C++ inserts a padding byte here to align the u16s that follow. Naming it
    /// explicitly keeps it initialised -- Rust does not zero struct padding, so
    /// an implicit gap would put uninitialised stack bytes on the wire and make
    /// frames non-reproducible.
    _pad: u8,
    pub manual_version: ManualVersion,
    pub suggested_durations: SuggestedDurations,
}

impl ModuleIdentity {
    /// Builds an identity with the padding byte zeroed, so the encoded frame is
    /// reproducible. `repo` is truncated to `MODULE_REPO_MAX_LEN` and NUL-padded.
    pub fn new(
        kind: ModuleType,
        repo: &[u8],
        manual_version: ManualVersion,
        suggested_durations: SuggestedDurations,
    ) -> Self {
        let mut buf = [0u8; MODULE_REPO_MAX_LEN];
        let n = if repo.len() > MODULE_REPO_MAX_LEN { MODULE_REPO_MAX_LEN } else { repo.len() };
        buf[..n].copy_from_slice(&repo[..n]);
        Self { kind, repo: buf, _pad: 0, manual_version, suggested_durations }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BombInfo {
    pub time: [u8; 6],
    pub strikes: u8,
    pub max_strikes: u8,
    pub total_puzzle_modules: u8,
    pub solved_puzzle_modules: u8,
    pub total_needy_modules: u8,
}

/// C++ gives an empty struct `sizeof == 1`, and `Dispatcher::send` puts that
/// byte on the wire. A fieldless Rust struct is zero-sized, so it needs an
/// explicit padding byte or the frame is one byte short of what C++ sends.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BombInfoRequest {
    _pad: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SolveAttempt {
    pub key: u8,
    pub strike: bool,
    pub fail: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SolveAttemptAck {
    pub key: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Start {
    pub manual_code: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Starting {
    pub manual_code: u16,
}

/// C++ gives an empty struct `sizeof == 1`, and `Dispatcher::send` puts that
/// byte on the wire. A fieldless Rust struct is zero-sized, so it needs an
/// explicit padding byte or the frame is one byte short of what C++ sends.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Stop {
    _pad: u8,
}

/// C++ gives an empty struct `sizeof == 1`, and `Dispatcher::send` puts that
/// byte on the wire. A fieldless Rust struct is zero-sized, so it needs an
/// explicit padding byte or the frame is one byte short of what C++ sends.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Heartbeat {
    _pad: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeartbeatAck {
    pub info: ModuleIdentity,
}

/// Compile-time lock on the wire format.
///
/// The protocol is raw struct memcpy with no versioning, so a layout change is
/// a silent runtime incompatibility between Rust and C++ modules on the same
/// network. These turn that into a build error instead. Values are taken from
/// the C++ probe in `stage1/cpp/wire_probe.cpp`.
mod wire_layout {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};

    const _: () = assert!(size_of::<ManualVersion>() == 6 && align_of::<ManualVersion>() == 2);
    const _: () = assert!(size_of::<SuggestedDurations>() == 4);

    const _: () = assert!(size_of::<ModuleIdentity>() == 76 && align_of::<ModuleIdentity>() == 2);
    const _: () = assert!(offset_of!(ModuleIdentity, kind) == 0);
    const _: () = assert!(offset_of!(ModuleIdentity, repo) == 1);
    const _: () = assert!(offset_of!(ModuleIdentity, _pad) == 65);
    // 66, not 65: C++ pads after the 64-byte repo array to align the u16s.
    const _: () = assert!(offset_of!(ModuleIdentity, manual_version) == 66);
    const _: () = assert!(offset_of!(ModuleIdentity, suggested_durations) == 72);

    const _: () = assert!(size_of::<BombInfo>() == 11 && align_of::<BombInfo>() == 1);
    const _: () = assert!(offset_of!(BombInfo, strikes) == 6);
    const _: () = assert!(offset_of!(BombInfo, total_needy_modules) == 10);

    const _: () = assert!(size_of::<SolveAttempt>() == 3);
    const _: () = assert!(size_of::<SolveAttemptAck>() == 1);
    const _: () = assert!(size_of::<Start>() == 2 && size_of::<Starting>() == 2);
    const _: () = assert!(size_of::<HeartbeatAck>() == 76);

    // The empty messages: 1 byte each in C++, not 0.
    const _: () = assert!(size_of::<BombInfoRequest>() == 1);
    const _: () = assert!(size_of::<Stop>() == 1);
    const _: () = assert!(size_of::<Heartbeat>() == 1);
}
