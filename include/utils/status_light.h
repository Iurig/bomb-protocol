#pragma once
#include <clock/timer.h>
#include <cstdint>

#define LOW 0x0
#define HIGH 0x1

const int STATUS_LIGHT_STRIKE_BLINK_DURATION = 1000;
const int STATUS_LIGHT_CONNECTING_BLINK_DURATION = 1000;
const int STATUS_LIGHT_OTA_BLINK_DURATION = 250;

enum class StatusLightType {
  CommonAnode,
  CommonCathode,
};

enum class StatusLightState {
  OTA,
  Connecting,
  Connected,
  Idle,
  Solved,
  Strike,
};

class StatusLight {
 public:
#ifdef ARDUINO
  StatusLight(int, int, StatusLightType type = StatusLightType::CommonAnode);
#endif
  StatusLight(int redPin, int greenPin, IClock& clock, StatusLightType type);
  void update();
  void set_state(StatusLightState);
  StatusLightState get_state();

 private:
  void setPin(int pin, bool state);
  int redPin, greenPin;
  StatusLightState state;
  Timer connecting_blink_timer, ota_blink_timer, strike_timer;
  bool blink_state = LOW, invert;
};
