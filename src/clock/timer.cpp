#include <clock/timer.h>

Timer::Timer(IClock& c) : clock(c), started(false) {}

void Timer::start(unsigned long ms, bool trigger_immediately) {
  last_successful_check = clock.millis();
  delay_ms = ms;
  started = true;
  should_trigger = trigger_immediately;
}

void Timer::stop() { started = false; }

bool Timer::running() { return started; }

bool Timer::check() {
  if (!started) return false;
  if (clock.millis() < last_successful_check + delay_ms && !should_trigger) return false;
  should_trigger = false;
  last_successful_check = clock.millis();
  return true;
};

unsigned long Timer::time_to_next_trigger() {
  if (!started) return -1;
  if (should_trigger) return 0;
  return last_successful_check + delay_ms - clock.millis();
}