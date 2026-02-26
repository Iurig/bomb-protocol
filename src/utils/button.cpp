#ifdef ARDUINO
#include <Arduino.h>
#include <utils/button.h>

const int DEBOUNCE_TIME = 50;
const int HOLD_TIME = 1000;

void Button::update() {
  bool pressed = digitalRead(pin);
  if (pressed != last_pressed) last_debounce_time = millis();
  if (millis() - last_debounce_time > DEBOUNCE_TIME) {
    ButtonState nextState = pressed ? Pressed : Released;
    if (pressed && millis() - last_debounce_time > HOLD_TIME) nextState = Held;
    if (nextState != state) {
      ButtonState last_state = state;
      state = nextState;
      if (state_change_callback) state_change_callback(state, last_state);
    }
  }
  last_pressed = pressed;
}

ButtonState Button::get_state() { return state; }

void Button::on_state_change(ButtonStateChangeCallback cb) { state_change_callback = cb; }

Button::Button(int pin) : pin(pin) { pinMode(pin, INPUT); }
#endif