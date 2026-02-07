#pragma once
#include <Arduino.h>

namespace OTA {
bool shouldStart();
void update();
void start(String version, String name);
bool running();
}; // namespace OTA