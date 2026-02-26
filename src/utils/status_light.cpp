#include <utils/status_light.h>

#include <cstdio>

#ifdef ARDUINO
#include <utils/arduino_defaults.h>
StatusLight::StatusLight(int redPin, int greenPin, StatusLightType type)
    : StatusLight(redPin, greenPin, default_clock(), type) {}
#endif

StatusLight::StatusLight(int redPin, int greenPin, IClock& clock, StatusLightType type)
    : redPin(redPin), greenPin(greenPin), connecting_blink_timer(clock), ota_blink_timer(clock), strike_timer(clock) {
  state = StatusLightState::Connecting;
  if (type == StatusLightType::CommonAnode) invert = true;
  if (type == StatusLightType::CommonCathode) invert = false;
#ifdef ARDUINO
  pinMode(redPin, OUTPUT);
  pinMode(greenPin, OUTPUT);
#endif
  connecting_blink_timer.start(STATUS_LIGHT_CONNECTING_BLINK_DURATION);
  ota_blink_timer.start(STATUS_LIGHT_OTA_BLINK_DURATION);
}

void StatusLight::setPin(int pin, bool state) {
  if (invert) state = !state;
#ifdef ARDUINO
  digitalWrite(pin, state);
#endif
}

void StatusLight::update() {
  if (state == StatusLightState::Connecting) {
    if (connecting_blink_timer.check()) blink_state = !blink_state;
    setPin(redPin, blink_state);
    setPin(greenPin, blink_state);
  } else if (state == StatusLightState::OTA) {
    if (ota_blink_timer.check()) blink_state = !blink_state;
    setPin(redPin, LOW);
    setPin(greenPin, blink_state);
  } else if (state == StatusLightState::Connected) {
    setPin(redPin, HIGH);
    setPin(greenPin, HIGH);
  } else if (state == StatusLightState::Idle) {
    setPin(redPin, LOW);
    setPin(greenPin, LOW);
  } else if (state == StatusLightState::Solved) {
    setPin(redPin, LOW);
    setPin(greenPin, HIGH);
  } else if (state == StatusLightState::Strike) {
    setPin(redPin, HIGH);
    setPin(greenPin, LOW);
    if (strike_timer.check()) set_state(StatusLightState::Idle);
  }
}

void StatusLight::set_state(StatusLightState s) {
  state = s;
  if (state == StatusLightState::Strike) strike_timer.start(STATUS_LIGHT_STRIKE_BLINK_DURATION);
}

StatusLightState StatusLight::get_state() { return state; }