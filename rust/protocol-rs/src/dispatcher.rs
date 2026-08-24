//! Port of `protocol/dispatcher.{h,cpp}`.
//!
//! The C++ dispatcher stores `std::function` callbacks that capture `this` from
//! the owning protocol. That is a self-reference, which Rust will not allow, so
//! decoding here returns a `Message` enum and the protocol matches on it.
//! Identical wire behaviour, no callback plumbing.

use crate::messages::*;
use crate::transport::MAX_FRAME;

#[derive(Clone, Copy)]
pub enum Message {
    BombInfo(BombInfo),
    BombInfoRequest(BombInfoRequest),
    SolveAttempt(SolveAttempt),
    SolveAttemptAck(SolveAttemptAck),
    Start(Start),
    Starting(Starting),
    Stop(Stop),
    Heartbeat(Heartbeat),
    HeartbeatAck(HeartbeatAck),
}

/// # Safety
/// `T` must be a `repr(C)` POD type.
unsafe fn as_bytes<T>(v: &T) -> &[u8] {
    core::slice::from_raw_parts(v as *const T as *const u8, core::mem::size_of::<T>())
}

fn read<T: Copy>(bytes: &[u8]) -> Option<T> {
    // The C++ `decodeAs` ignores `len` entirely and memcpy's `sizeof(T)`
    // regardless, so a short frame reads past the end of the packet. Checking
    // here is a deliberate divergence: same wire format, no out-of-bounds read.
    if bytes.len() < core::mem::size_of::<T>() {
        return None;
    }
    let mut v = core::mem::MaybeUninit::<T>::uninit();
    unsafe {
        core::ptr::copy_nonoverlapping(
            bytes.as_ptr(),
            v.as_mut_ptr() as *mut u8,
            core::mem::size_of::<T>(),
        );
        Some(v.assume_init())
    }
}

/// Encodes `[type byte][raw struct bytes]`, matching `Dispatcher::send`.
pub fn encode<T>(ty: MessageType, msg: &T, out: &mut [u8; MAX_FRAME]) -> usize {
    let payload = unsafe { as_bytes(msg) };
    out[0] = ty as u8;
    out[1..1 + payload.len()].copy_from_slice(payload);
    1 + payload.len()
}

/// Decodes a full frame, type byte included. `None` for unknown message types
/// and for frames too short to carry their payload.
pub fn decode(frame: &[u8]) -> Option<Message> {
    if frame.is_empty() {
        return None;
    }
    let body = &frame[1..];
    match frame[0] {
        x if x == MessageType::BombInfo as u8 => read(body).map(Message::BombInfo),
        x if x == MessageType::BombInfoRequest as u8 => read(body).map(Message::BombInfoRequest),
        x if x == MessageType::SolveAttempt as u8 => read(body).map(Message::SolveAttempt),
        x if x == MessageType::SolveAttemptAck as u8 => read(body).map(Message::SolveAttemptAck),
        x if x == MessageType::Start as u8 => read(body).map(Message::Start),
        x if x == MessageType::Starting as u8 => read(body).map(Message::Starting),
        x if x == MessageType::Stop as u8 => read(body).map(Message::Stop),
        x if x == MessageType::Heartbeat as u8 => read(body).map(Message::Heartbeat),
        x if x == MessageType::HeartbeatAck as u8 => read(body).map(Message::HeartbeatAck),
        _ => None,
    }
}
