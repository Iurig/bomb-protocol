#ifdef ARDUINO
#pragma once
#include <NimBLEDevice.h>
#include <ble/interface.h>

#include <vector>

class EspBLEConfigServer : public IBLEConfigServer {
 public:
  void init(BLEConfigCallbacks callbacks) override;
  void set_enabled(bool enabled) override;
  void update() override;

 private:
  BLEConfigCallbacks callbacks;

  NimBLEServer* server = nullptr;
  NimBLECharacteristic* duration_characteristic = nullptr;
  NimBLECharacteristic* max_strikes_characteristic = nullptr;
  NimBLECharacteristic* manual_code_characteristic = nullptr;
  NimBLECharacteristic* module_manifest_characteristic = nullptr;

  std::vector<uint8_t> last_module_manifest_bytes;

  bool built = false;
  bool enabled = false;

  void build();
};
#endif  // ARDUINO
