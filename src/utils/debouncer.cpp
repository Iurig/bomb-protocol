#ifdef ARDUINO
#include <Arduino.h>
#include <utils/debouncer.h>

const unsigned long DEBOUNCE_TIME = 50;

void Debouncer::update() {
  bool pressed = digitalRead(pin);
  if (pressed != last_state) last_debounce_time = millis();
  if (millis() - last_debounce_time > DEBOUNCE_TIME) state = pressed;
  last_state = pressed;
}

bool Debouncer::get_state() { return state; }

Debouncer::Debouncer(uint8_t pin, uint8_t mode = INPUT) : pin(pin) { pinMode(pin, mode); }
#endif