# hal-idf

The two parts of bomb-protocol's hardware tier that do not fit on bare metal:
**OTA** and the **BLE config server**. Uses Rust `std`, which on this target is
provided by ESP-IDF's newlib and pthreads.

| C++ | Rust |
|---|---|
| `ota/esp_async_web_server_ota.{h,cpp}` | `ota.rs` |
| `ble/esp_ble_config_server.{h,cpp}` | `ble.rs` |

Everything else in the tier is in `../hal-esp`, on bare-metal `esp-hal`.

## Why these two are here and not there

OTA needs NVS, a Wi-Fi driver, an HTTP server and an OTA partition writer. On
ESP-IDF those are four library calls. On `esp-hal` all four would have to be
built starting from a TCP stack, which is most of the work rather than a detail.

BLE could go either way — `esp-radio` does BLE — but the C++ uses NimBLE, and
`esp32-nimble` is the same stack with the same semantics, so it stays a port
instead of becoming a rewrite.

## Status

Both compile clean, zero warnings. **Neither has been flashed or run.** This is
a compile-and-link result.

## Build

```bash
export CARGO_TARGET_DIR=C:/e     # see below -- this is not optional on Windows
cargo build --release
```

First build downloads and compiles ESP-IDF v5.3.2 (about 1,090 targets) and
takes a long while.

## Four things that had to be true before this would build

Worth recording, because none of them apply on the `esp-hal` path and together
they are the real cost of entry here.

**Short output path.** `esp-idf-sys` refuses outright:

```
Too long output directory ... Shorten your project path down to
no more than 10 characters (or use WSL2 ...)
```

ESP-IDF builds through CMake and hits Windows path limits. `CARGO_TARGET_DIR`
has to point somewhere like `C:\e`. Note that this in turn breaks
`cargo metadata` resolution, which emits a harmless warning.

**Bluetooth enabled in the SDK.** ESP-IDF ships with Bluetooth off, so the
generated bindings contain no NimBLE symbols at all and `esp32-nimble` fails
with 653 errors that all look like the crate is broken. It is not; see
`sdkconfig.defaults`.

**Flash size matching the partition table.** Asking for two OTA partitions
against ESP-IDF's default 2 MB assumption fails with
`Partitions tables occupies 3.1MB ... which does not fit`. esp32dev boards have
4 MB, which has to be stated explicitly.

**mDNS is gone from core.** `esp_idf_svc::mdns` is gated behind an ESP-IDF
component that moved out of core in v5.x. The C++ uses it only to give the OTA
page the hostname `ktane-ota`; this port drops it, so the page is reached by IP.
Adding the managed component back is possible and was not worth another layer of
configuration for a nicety.

## Deliberate differences from the C++

**BLE callbacks became shared state.** The C++ hands the server a
`BLEConfigCallbacks` of seven `std::function`s that reach back into
`MainModule` — the self-reference Rust rejects. Here the server and the module
share one `Arc<Mutex<Config>>`: reads observe it, writes mutate it. Same
behaviour, no callbacks. The wire format is unchanged, so existing BLE clients
keep working.

**Multipart parsing is hand-rolled.** `ESPAsyncWebServer` strips
`multipart/form-data` for you; `esp_http_server` does not. `write_firmware`
skips to the end of the part header and holds back a 128-byte tail so the
closing boundary is never written into the partition. The upload page is
unchanged, so the flow from the browser is identical. This is the piece I would
most want tested on hardware before trusting it.

**The BLE stack is never deinitialised**, matching the C++ comment: tearing down
the shared controller would disturb Wi-Fi/ESP-NOW coexistence, so "off" means
not advertising and not connectable.
