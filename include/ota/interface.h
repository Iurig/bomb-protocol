#pragma once
#include <string>

class IOTA {
 public:
  virtual bool should_start();
  virtual void start(std::string version, std::string name);
  virtual void update();
  virtual bool is_running();
};