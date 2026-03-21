#pragma once
#include "clock/interface.h"

class Timer {
 private:
  IClock& clock;
  unsigned long delay_ms;
  unsigned long last_successful_check;
  bool should_trigger;
  bool started;

 public:
  Timer(IClock& clock);
  void start(unsigned long, bool trigger_immediately = false);
  void stop();
  bool running();
  bool check();
  unsigned long time_to_next_trigger();
};