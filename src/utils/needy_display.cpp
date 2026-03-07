#include <utils/needy_display.h>

constexpr uint8_t digit_to_segments[10] = {
    0b00111111,  // 0  ABCDEF
    0b00000110,  // 1  BC
    0b01011011,  // 2  ABDEG
    0b01001111,  // 3  ABCDG
    0b01100110,  // 4  BCFG
    0b01101101,  // 5  ACDFG
    0b01111101,  // 6  ACDEFG
    0b00000111,  // 7  ABC
    0b01111111,  // 8  ABCDEFG
    0b01101111   // 9  ABCDFG
};

#ifdef ARDUINO
#include <Arduino.h>
#include <utils/arduino_defaults.h>
NeedyDisplay::NeedyDisplay(NeedyDisplayPins pins) : NeedyDisplay(pins, default_clock()) {}
#endif

NeedyDisplay::NeedyDisplay(NeedyDisplayPins pins, IClock& clock) : timer(clock), pins(pins) {}

void NeedyDisplay::set_timer_seconds(unsigned long seconds) { timer.start(seconds * 1000UL); }
unsigned long NeedyDisplay::get_timer_milliseconds() { return timer.time_to_next_trigger(); }
void NeedyDisplay::on_timer_end(TimerEndCallback cb) { timer_end_callback = cb; }

void NeedyDisplay::refresh_display() {
  unsigned long seconds = get_timer_milliseconds() / 1000;
  int ones = seconds % 10;
  int tenths = (seconds / 10) % 10;
  uint8_t digit_to_show = show_digit_1 ? digit_to_segments[tenths] : digit_to_segments[ones];
#ifdef ARDUINO
  digitalWrite(pins.digit_1, LOW);
  digitalWrite(pins.digit_2, LOW);

  digitalWrite(pins.latch, LOW);
  for (int i = 7; i >= 0; i--) {
    digitalWrite(pins.clock, LOW);
    digitalWrite(pins.serial, (digit_to_show >> i) & 1);
    digitalWrite(pins.clock, HIGH);
  }
  digitalWrite(pins.latch, HIGH);

  if (show_digit_1)
    digitalWrite(pins.digit_1, HIGH);
  else
    digitalWrite(pins.digit_2, HIGH);
#endif
  show_digit_1 = !show_digit_1;
}

void NeedyDisplay::setup() {
#ifdef ARDUINO
  pinMode(pins.serial, OUTPUT);
  pinMode(pins.clock, OUTPUT);
  pinMode(pins.latch, OUTPUT);
  pinMode(pins.digit_1, OUTPUT);
  pinMode(pins.digit_2, OUTPUT);
  show_digit_1 = true;
#endif
}
void NeedyDisplay::update() {
  if (timer_end_callback && timer.check()) timer_end_callback();
  refresh_display();
}