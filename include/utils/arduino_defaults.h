#pragma once
#include "clock/arduino.h"
#include "ota/esp_async_web_server_ota.h"
#include "transport/esp_now.h"

static IClock& default_clock() {
  static ArduinoClock c;
  return c;
}

static ITransport& default_transport() {
  static EspNowTransport t;
  return t;
}

static IOTA& default_ota() {
  static EspAsyncWebServerOTA ota(default_clock());
  return ota;
}