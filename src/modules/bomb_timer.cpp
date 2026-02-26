#include <modules/bomb_timer.h>

std::string get_remaining_time_string(unsigned long elapsed, unsigned long duration, bool show_millis) {
  unsigned long remaining = duration - elapsed;
  int minutes = remaining / ONE_MINUTE;
  int seconds = (remaining % ONE_MINUTE) / ONE_SECOND;
  int milliseconds = (remaining % ONE_SECOND) / 10;
  char result[6];
  if (minutes == 0 && show_millis)
    sprintf(result, "%02d.%02d", seconds, milliseconds);
  else
    sprintf(result, "%02d:%02d", minutes, seconds);
  return std::string(result);
}

void BombTimer::reset() {
  started = false;
  timer_finished = false;
  last_elapsed_time_update = clock.millis();
  for (int i = 0; i < SPEED_STAGES; i++) elapsed_time_for_speed[i] = 0;
}

BombTimer::BombTimer(IClock& clock) : clock(clock), started(false), timer_finished(false) {}

void BombTimer::start() {
  reset();
  started = true;
}

void BombTimer::stop() { started = false; }

unsigned long BombTimer::get_elapsed_time() {
  unsigned long elapsed = 0;
  unsigned long speed_stages = SPEED_STAGES;
  for (unsigned long i = 0; i < SPEED_STAGES; i++)
    elapsed += (elapsed_time_for_speed[i] * speed_stages) / (speed_stages - i);
  return std::min(elapsed, duration);
}

uint8_t BombTimer::get_speed(uint8_t strikes) { return std::min(strikes, (uint8_t)(SPEED_STAGES - 1)); }

unsigned long BombTimer::get_duration() { return duration; }
void BombTimer::set_duration(unsigned long d) { duration = d; }

std::string BombTimer::get_time_to_start_string(unsigned long start_time) {
  return get_remaining_time_string(clock.millis(), std::max(clock.millis(), start_time), true);
}

std::string BombTimer::get_time_string(bool show_millis = true) {
  return get_remaining_time_string(get_elapsed_time(), duration, show_millis);
}

unsigned long BombTimer::get_time_to_next_second(uint8_t strikes) {
  unsigned long remaining = ONE_SECOND - (get_elapsed_time() % ONE_SECOND);
  return (remaining * (SPEED_STAGES - get_speed(strikes))) / SPEED_STAGES;
}

void BombTimer::update(uint8_t strikes) {
  if (!started) return;
  unsigned long current_time = clock.millis();
  elapsed_time_for_speed[get_speed(strikes)] += current_time - last_elapsed_time_update;
  last_elapsed_time_update = current_time;
  if (get_elapsed_time() >= duration) {
    started = false;
    timer_finished = true;
  }
}

bool BombTimer::running() { return started; }

bool BombTimer::has_timer_finished() { return timer_finished; }