#ifdef ARDUINO
#pragma once
#include <Arduino.h>
#include <clock/interface.h>

class ArduinoClock : public IClock {
 public:
  ~ArduinoClock() override = default;

  unsigned long millis() const override { return ::millis(); }
};

#endif  // ARDUINO