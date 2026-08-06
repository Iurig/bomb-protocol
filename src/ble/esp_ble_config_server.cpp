#ifdef ARDUINO
#include <ble/esp_ble_config_server.h>

namespace {
constexpr const char* SERVICE_UUID = "7a2e0f2a-6b3d-4e9a-9c1b-2f9d6a7c5e10";
constexpr const char* DURATION_CHARACTERISTIC_UUID = "7a2e0f2b-6b3d-4e9a-9c1b-2f9d6a7c5e10";
constexpr const char* MAX_STRIKES_CHARACTERISTIC_UUID = "7a2e0f2c-6b3d-4e9a-9c1b-2f9d6a7c5e10";
constexpr const char* MANUAL_CODE_CHARACTERISTIC_UUID = "7a2e0f2d-6b3d-4e9a-9c1b-2f9d6a7c5e10";

// Values are transferred as raw little-endian bytes matching the underlying C++ type.
class DurationCallbacks : public NimBLECharacteristicCallbacks {
 public:
  explicit DurationCallbacks(BLEConfigCallbacks* callbacks) : callbacks(callbacks) {}

  void onRead(NimBLECharacteristic* characteristic, NimBLEConnInfo&) override {
    uint32_t value = callbacks->get_duration ? callbacks->get_duration() : 0;
    characteristic->setValue<uint32_t>(value);
  }

  void onWrite(NimBLECharacteristic* characteristic, NimBLEConnInfo&) override {
    if (callbacks->set_duration) callbacks->set_duration(characteristic->getValue<uint32_t>());
  }

 private:
  BLEConfigCallbacks* callbacks;
};

class MaxStrikesCallbacks : public NimBLECharacteristicCallbacks {
 public:
  explicit MaxStrikesCallbacks(BLEConfigCallbacks* callbacks) : callbacks(callbacks) {}

  void onRead(NimBLECharacteristic* characteristic, NimBLEConnInfo&) override {
    uint8_t value = callbacks->get_max_strikes ? callbacks->get_max_strikes() : 0;
    characteristic->setValue<uint8_t>(value);
  }

  void onWrite(NimBLECharacteristic* characteristic, NimBLEConnInfo&) override {
    if (callbacks->set_max_strikes) callbacks->set_max_strikes(characteristic->getValue<uint8_t>());
  }

 private:
  BLEConfigCallbacks* callbacks;
};

class ManualCodeCallbacks : public NimBLECharacteristicCallbacks {
 public:
  explicit ManualCodeCallbacks(BLEConfigCallbacks* callbacks) : callbacks(callbacks) {}

  void onRead(NimBLECharacteristic* characteristic, NimBLEConnInfo&) override {
    uint16_t value = callbacks->get_manual_code ? callbacks->get_manual_code() : 0;
    characteristic->setValue<uint16_t>(value);
  }

  void onWrite(NimBLECharacteristic* characteristic, NimBLEConnInfo&) override {
    if (callbacks->set_manual_code) callbacks->set_manual_code(characteristic->getValue<uint16_t>());
  }

 private:
  BLEConfigCallbacks* callbacks;
};
}  // namespace

void EspBLEConfigServer::init(BLEConfigCallbacks callbacks) { this->callbacks = callbacks; }

void EspBLEConfigServer::build() {
  if (built) return;
  built = true;

  NimBLEDevice::init("KTANE Main Module");
  server = NimBLEDevice::createServer();
  NimBLEService* service = server->createService(SERVICE_UUID);

  duration_characteristic = service->createCharacteristic(
      DURATION_CHARACTERISTIC_UUID, NIMBLE_PROPERTY::READ | NIMBLE_PROPERTY::WRITE);
  duration_characteristic->setCallbacks(new DurationCallbacks(&callbacks));

  max_strikes_characteristic = service->createCharacteristic(
      MAX_STRIKES_CHARACTERISTIC_UUID, NIMBLE_PROPERTY::READ | NIMBLE_PROPERTY::WRITE);
  max_strikes_characteristic->setCallbacks(new MaxStrikesCallbacks(&callbacks));

  manual_code_characteristic = service->createCharacteristic(
      MANUAL_CODE_CHARACTERISTIC_UUID, NIMBLE_PROPERTY::READ | NIMBLE_PROPERTY::WRITE);
  manual_code_characteristic->setCallbacks(new ManualCodeCallbacks(&callbacks));

  server->start();

  NimBLEAdvertising* advertising = NimBLEDevice::getAdvertising();
  advertising->addServiceUUID(SERVICE_UUID);
}

void EspBLEConfigServer::set_enabled(bool should_be_enabled) {
  if (should_be_enabled == enabled) return;
  enabled = should_be_enabled;

  if (enabled) {
    build();
    NimBLEDevice::startAdvertising();
    return;
  }

  // Never call NimBLEDevice::deinit() here: it tears down the shared BT controller, which would
  // disturb WiFi/ESP-NOW coexistence. "Off" means not discoverable/connectable.
  NimBLEDevice::stopAdvertising();
  if (server == nullptr) return;
  for (auto conn_handle : server->getPeerDevices()) {
    server->disconnect(conn_handle);
  }
}

void EspBLEConfigServer::update() {
  if (enabled && built && !NimBLEDevice::getAdvertising()->isAdvertising()) {
    NimBLEDevice::startAdvertising();
  }
}
#endif  // ARDUINO
