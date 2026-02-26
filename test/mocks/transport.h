#pragma once
#include <transport/interface.h>

#include <algorithm>
#include <functional>
#include <vector>

class MockTransport final : public ITransport {
 public:
  explicit MockTransport(MacAddress mac) : mac_(mac) {}

  ~MockTransport() override {
    auto& r = registry();
    r.erase(std::remove(r.begin(), r.end(), this), r.end());
  }

  bool init() override {
    registry().push_back(this);
    return true;
  }

  bool send(MacAddress dest, const uint8_t* data, size_t len) override {
    for (auto* t : registry()) {
      if (t->mac_ == dest) {
        t->deliver(mac_, data, len);
        return true;
      }
    }
    return false;
  }

  bool broadcast(const uint8_t* data, size_t len) override {
    for (auto* t : registry()) {
      if (t != this) {
        t->deliver(mac_, data, len);
      }
    }
    return true;
  }

  bool add_peer(MacAddress) override { return true; }

  void on_receive(std::function<void(MacAddress, const uint8_t*, size_t)> cb) override { rx_.push_back(std::move(cb)); }

 private:
  MacAddress mac_;
  std::vector<std::function<void(MacAddress, const uint8_t*, size_t)>> rx_;

  static std::vector<MockTransport*>& registry() {
    static std::vector<MockTransport*> r;
    return r;
  }

  void deliver(MacAddress src, const uint8_t* data, size_t len) {
    auto callbacks = rx_;
    for (auto& cb : callbacks) {
      cb(src, data, len);
    }
  }
};
