#pragma once
#include <clock/timer.h>

#include <functional>
#include <vector>

using TimerEndCallback = std::function<void()>;

struct NeedyDisplayPins {
  int serial, clock, latch;
  int digit_1, digit_2;
};

class NeedyDisplay {
 private:
  Timer timer;
  TimerEndCallback timer_end_callback;

  NeedyDisplayPins pins;

  bool show_digit_1;
  void refresh_display();

 public:
#ifdef ARDUINO
  NeedyDisplay(NeedyDisplayPins);
#endif
  NeedyDisplay(NeedyDisplayPins, IClock&);

  void set_timer_seconds(unsigned long);
  unsigned long get_timer_milliseconds();
  void on_timer_end(TimerEndCallback);

  void setup();
  void update();
};