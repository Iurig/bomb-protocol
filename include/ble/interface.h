#pragma once
#include <cstdint>
#include <functional>
#include <protocol/messages.h>
#include <vector>

using GetDurationFn = std::function<unsigned long()>;
using SetDurationFn = std::function<void(unsigned long)>;
using GetMaxStrikesFn = std::function<uint8_t()>;
using SetMaxStrikesFn = std::function<void(uint8_t)>;
using GetManualCodeFn = std::function<uint16_t()>;
using SetManualCodeFn = std::function<void(uint16_t)>;
using GetModulesFn = std::function<std::vector<ModuleIdentity>()>;

struct BLEConfigCallbacks {
  GetDurationFn get_duration;
  SetDurationFn set_duration;
  GetMaxStrikesFn get_max_strikes;
  SetMaxStrikesFn set_max_strikes;
  GetManualCodeFn get_manual_code;
  SetManualCodeFn set_manual_code;
  GetModulesFn get_modules;
};

class IBLEConfigServer {
 public:
  // Pure, with a virtual destructor, matching ITransport / IClock / IOTA.
  // Previously these were declared but never defined and not pure, so the
  // vtable had no key function and was never emitted -- the native test
  // build failed to link against it.
  virtual ~IBLEConfigServer() = default;
  virtual void init(BLEConfigCallbacks callbacks) = 0;
  virtual void set_enabled(bool enabled) = 0;
  virtual void update() = 0;
};
