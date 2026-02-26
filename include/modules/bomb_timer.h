#pragma once
#include <clock/interface.h>

#include <cstdint>
#include <string>

const unsigned long ONE_SECOND = 1000U;
const unsigned long ONE_MINUTE = 60U * ONE_SECOND;
const uint8_t SPEED_STAGES = 4;

class BombTimer {
 private:
  IClock& clock;

  bool timer_finished;
  bool started;

  unsigned long duration;
  unsigned long last_elapsed_time_update;
  unsigned long elapsed_time_for_speed[SPEED_STAGES];
  unsigned long get_elapsed_time();

 public:
  BombTimer(IClock& c);

  void start();
  void stop();
  void reset();
  void update(uint8_t);

  uint8_t get_speed(uint8_t strikes);

  void set_duration(unsigned long);
  unsigned long get_duration();

  unsigned long get_time_to_next_second(uint8_t);
  std::string get_time_to_start_string(unsigned long);
  std::string get_time_string(bool);

  bool running();
  bool has_timer_finished();
};

std::string get_remaining_time_string(unsigned long elapsed, unsigned long duration, bool show_millis = true);