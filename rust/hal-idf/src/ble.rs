//! Port of `ble/esp_ble_config_server.{h,cpp}`.
//!
//! The C++ passes a `BLEConfigCallbacks` struct of seven `std::function`s that
//! reach back into `MainModule`. That is the self-reference pattern Rust
//! rejects, so instead the server and the module share one `Arc<Mutex<Config>>`:
//! BLE reads observe it, BLE writes mutate it, and the module does the same
//! from its own side. Same behaviour, no callbacks.

use alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, Ordering};

use esp32_nimble::{
    utilities::BleUuid, uuid128, BLEAdvertisementData, BLEDevice, BLEServer, NimbleProperties,
};
use protocol_rs::messages::ModuleIdentity;
use std::sync::Mutex;
use std::vec::Vec;

extern crate alloc;

const SERVICE_UUID: BleUuid = uuid128!("7a2e0f2a-6b3d-4e9a-9c1b-2f9d6a7c5e10");
const DURATION_UUID: BleUuid = uuid128!("7a2e0f2b-6b3d-4e9a-9c1b-2f9d6a7c5e10");
const MAX_STRIKES_UUID: BleUuid = uuid128!("7a2e0f2c-6b3d-4e9a-9c1b-2f9d6a7c5e10");
const MANUAL_CODE_UUID: BleUuid = uuid128!("7a2e0f2d-6b3d-4e9a-9c1b-2f9d6a7c5e10");
const MODULE_MANIFEST_UUID: BleUuid = uuid128!("7a2e0f2e-6b3d-4e9a-9c1b-2f9d6a7c5e10");

/// Everything the BLE surface exposes. Values are little-endian raw bytes of
/// the underlying type, exactly as the C++ transfers them, so existing clients
/// keep working.
#[derive(Default)]
pub struct Config {
    pub duration_ms: u32,
    pub max_strikes: u8,
    pub manual_code: u16,
    pub modules: Vec<ModuleIdentity>,
}

pub type SharedConfig = Arc<Mutex<Config>>;

/// `[count][count * sizeof(ModuleIdentity)]`, matching
/// `build_module_manifest_bytes` in the C++.
fn manifest_bytes(config: &Config) -> Vec<u8> {
    let count = core::cmp::min(config.modules.len(), 255) as u8;
    let mut bytes = Vec::with_capacity(1 + count as usize * core::mem::size_of::<ModuleIdentity>());
    bytes.push(count);
    for module in config.modules.iter().take(count as usize) {
        let raw = unsafe {
            core::slice::from_raw_parts(
                module as *const ModuleIdentity as *const u8,
                core::mem::size_of::<ModuleIdentity>(),
            )
        };
        bytes.extend_from_slice(raw);
    }
    bytes
}

pub struct BleConfigServer {
    config: SharedConfig,
    server: &'static mut BLEServer,
    manifest: Arc<Mutex<Vec<u8>>>,
    manifest_characteristic:
        Arc<esp32_nimble::utilities::mutex::Mutex<esp32_nimble::BLECharacteristic>>,
    enabled: AtomicBool,
}

impl BleConfigServer {
    pub fn new(config: SharedConfig) -> Self {
        let device = BLEDevice::take();
        let server = device.get_server();
        let service = server.create_service(SERVICE_UUID);

        // Duration: u32 little-endian.
        let duration = service
            .lock()
            .create_characteristic(DURATION_UUID, NimbleProperties::READ | NimbleProperties::WRITE);
        {
            let read_cfg = config.clone();
            let write_cfg = config.clone();
            duration
                .lock()
                .on_read(move |c, _| {
                    let v = read_cfg.lock().unwrap().duration_ms;
                    c.set_value(&v.to_le_bytes());
                })
                .on_write(move |args| {
                    if let Ok(bytes) = <[u8; 4]>::try_from(args.recv_data()) {
                        write_cfg.lock().unwrap().duration_ms = u32::from_le_bytes(bytes);
                    }
                });
        }

        // Max strikes: u8.
        let max_strikes = service.lock().create_characteristic(
            MAX_STRIKES_UUID,
            NimbleProperties::READ | NimbleProperties::WRITE,
        );
        {
            let read_cfg = config.clone();
            let write_cfg = config.clone();
            max_strikes
                .lock()
                .on_read(move |c, _| {
                    let v = read_cfg.lock().unwrap().max_strikes;
                    c.set_value(&[v]);
                })
                .on_write(move |args| {
                    if let Some(&v) = args.recv_data().first() {
                        write_cfg.lock().unwrap().max_strikes = v;
                    }
                });
        }

        // Manual code: u16 little-endian.
        let manual_code = service.lock().create_characteristic(
            MANUAL_CODE_UUID,
            NimbleProperties::READ | NimbleProperties::WRITE,
        );
        {
            let read_cfg = config.clone();
            let write_cfg = config.clone();
            manual_code
                .lock()
                .on_read(move |c, _| {
                    let v = read_cfg.lock().unwrap().manual_code;
                    c.set_value(&v.to_le_bytes());
                })
                .on_write(move |args| {
                    if let Ok(bytes) = <[u8; 2]>::try_from(args.recv_data()) {
                        write_cfg.lock().unwrap().manual_code = u16::from_le_bytes(bytes);
                    }
                });
        }

        // Module manifest: read plus notify on change.
        let manifest_characteristic = service.lock().create_characteristic(
            MODULE_MANIFEST_UUID,
            NimbleProperties::READ | NimbleProperties::NOTIFY,
        );
        {
            let read_cfg = config.clone();
            manifest_characteristic.lock().on_read(move |c, _| {
                let bytes = manifest_bytes(&read_cfg.lock().unwrap());
                c.set_value(&bytes);
            });
        }

        server.start().ok();

        // The advertisement payload is built separately and handed to the
        // advertiser, rather than mutated on the advertiser itself.
        let mut adv_data = BLEAdvertisementData::new();
        adv_data.name("KTANE Main Module").add_service_uuid(SERVICE_UUID);
        let _ = device.get_advertising().lock().set_data(&mut adv_data);

        Self {
            config,
            server,
            manifest: Arc::new(Mutex::new(Vec::new())),
            manifest_characteristic,
            enabled: AtomicBool::new(false),
        }
    }

    pub fn set_enabled(&mut self, should_be_enabled: bool) {
        if should_be_enabled == self.enabled.load(Ordering::Relaxed) {
            return;
        }
        self.enabled.store(should_be_enabled, Ordering::Relaxed);

        let device = BLEDevice::take();
        if should_be_enabled {
            let _ = device.get_advertising().lock().start();
            return;
        }

        // Never deinit the BLE stack here: it tears down the shared controller,
        // which would disturb Wi-Fi/ESP-NOW coexistence. "Off" means not
        // discoverable and not connectable. Same reasoning as the C++.
        let _ = device.get_advertising().lock().stop();
        let handles: Vec<u16> = self.server.connections().map(|c| c.conn_handle()).collect();
        for handle in handles {
            let _ = self.server.disconnect(handle);
        }
    }

    /// Notifies subscribers when the module list changes, mirroring the C++
    /// which diffs the encoded bytes rather than the module list itself.
    pub fn update(&mut self) {
        if !self.enabled.load(Ordering::Relaxed) {
            return;
        }
        let bytes = manifest_bytes(&self.config.lock().unwrap());
        let mut last = self.manifest.lock().unwrap();
        if *last != bytes {
            *last = bytes.clone();
            let mut c = self.manifest_characteristic.lock();
            c.set_value(&bytes);
            c.notify();
        }
    }
}
