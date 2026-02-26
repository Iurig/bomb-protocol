#ifdef ARDUINO
#pragma once
#include <Arduino.h>
#include <ESPAsyncWebServer.h>
#include <ESPmDNS.h>
#include <Preferences.h>
#include <Update.h>
#include <WiFi.h>
#include <clock/interface.h>
#include <clock/timer.h>
#include <ota/interface.h>

#ifndef BAUD_RATE
#define BAUD_RATE 9600
#endif

constexpr const char* POWER_CYCLE_COUNT_KEY = "cycle_count";
constexpr unsigned long POWER_CYCLE_THRESHOLD_MS = 3000;
constexpr int NUMBER_OF_POWER_CYCLES_FOR_OTA = 3;
constexpr unsigned long WIFI_WAIT = 10000;

class EspAsyncWebServerOTA : public IOTA {
 private:
  AsyncWebServer server;
  Preferences preferences;
  Timer power_cycle_timeout_timer;

  bool could_be_power_cycle = true;
  bool running = false;

  void reset_power_cycle_count();

 public:
  EspAsyncWebServerOTA(IClock&);
  bool should_start() override;
  void start(std::string version, std::string name) override;
  void update() override;
  bool is_running() override;
};
#endif  // ARDUINO