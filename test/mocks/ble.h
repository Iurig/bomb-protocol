#pragma once
#include <ble/interface.h>

class MockBLEConfigServer : public IBLEConfigServer {
 public:
  void init(BLEConfigCallbacks callbacks) override { this->callbacks = callbacks; }
  void set_enabled(bool e) override { enabled = e; }
  void update() override {}

  BLEConfigCallbacks callbacks;
  bool enabled = false;
};
