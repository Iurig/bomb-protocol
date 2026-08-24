#pragma once
#include <clock/timer.h>
#include <cstdint>

#include <functional>
#include <vector>

struct NeedyDisplayPins {
  int serial, clock, latch;
  int digit_1, digit_2;
};

class NeedyDisplay {
 private:
  NeedyDisplayPins pins;

  unsigned long number;

  bool show_digit_1;
  void refresh_display();

  bool is_off;

 public:
#ifdef ARDUINO
  NeedyDisplay(NeedyDisplayPins);
#endif
  NeedyDisplay(NeedyDisplayPins, IClock&);

  void set(unsigned long);
  void off();

  void setup();
  void update();
};