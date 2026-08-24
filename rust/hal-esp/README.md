# hal-esp

esp-hal implementations of bomb-protocol's hardware interfaces -- the tier the
C++ keeps behind `#ifdef ARDUINO`. No Arduino, no ESP-IDF.

| C++ | Rust |
|---|---|
| `transport/esp_now.{h,cpp}` | `transport.rs` |
| `clock/arduino.h` | `clock.rs` |
| `utils/status_light.{h,cpp}` | `status_light.rs` |
| `utils/button.{h,cpp}` | `button.rs` |
| `utils/debouncer.{h,cpp}` | `debouncer.rs` |
| `utils/needy_display.{h,cpp}` | `needy_display.rs` |

## Not ported

**`ble/esp_ble_config_server.cpp`** and **`ota/esp_async_web_server_ota.cpp`**.

Both need services esp-hal does not provide. OTA in particular wants a TCP
stack, an HTTP server, a partition writer and NVS; on ESP-IDF those are four
library calls, on bare metal they are the bulk of the work. These belong on the
esp-idf path instead -- see `rust/hal-idf`.

## Two reshapes, not transcriptions

`Button`'s `std::function` callback became a polled `poll_state_change()`, for
the same reason the protocol port dropped its callbacks: a closure capturing the
owner is a self-reference Rust rejects.

Every peripheral takes `&impl Clock` per call rather than storing a reference,
which keeps these types free of lifetime parameters and lets several of them
share one clock.

`NeedyDisplay` is a straight transcription -- it is bit-banged over a shift
register, so only the `digitalWrite` calls changed.
