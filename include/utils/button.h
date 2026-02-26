#pragma once
#include <functional>

enum ButtonState {
  Released,
  Pressed,
  Held,
};

using ButtonStateChangeCallback = std::function<void(ButtonState, ButtonState)>;

struct Button {
 private:
  int pin;
  bool last_pressed;
  ButtonState state;
  unsigned long last_debounce_time;
  ButtonStateChangeCallback state_change_callback;

 public:
  Button() {}
  Button(int);
  void update();
  ButtonState get_state();
  void on_state_change(ButtonStateChangeCallback);
};