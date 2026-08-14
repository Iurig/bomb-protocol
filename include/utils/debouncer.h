#include <Arduino.h>

struct Debouncer {
 private:
  uint8_t pin;
  bool state;
  bool last_state;
  unsigned long last_debounce_time;

 public:
  Debouncer(uint8_t, uint8_t);
  void update();
  bool get_state();
};