#pragma once
#include <clock/interface.h>

class MockClock: public IClock {
private:
  unsigned long time_ms = 0;
public:
  explicit MockClock() {}
  unsigned long millis() const override {
    return time_ms;
  }
  void set_time(unsigned long t) {
    time_ms = t;
  }
};