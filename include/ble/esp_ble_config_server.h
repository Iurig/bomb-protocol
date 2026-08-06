#ifdef ARDUINO
#pragma once
#include <NimBLEDevice.h>
#include <ble/interface.h>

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

  bool built = false;
  bool enabled = false;

  void build();
};
#endif  // ARDUINO
