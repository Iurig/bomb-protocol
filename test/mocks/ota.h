#pragma once
#include <ota/interface.h>

class MockOTA : public IOTA {
 public:
  bool should_start() override { return false; }
  void start(std::string version, std::string name) override {}
  void update() override {}
  bool is_running() override { return false; }
};