#ifdef ARDUINO
#pragma once
#include <Wifi.h>
#include <esp_now.h>

#include <array>

#include "transport/interface.h"

class EspNowTransport : public ITransport {
 public:
  EspNowTransport();
  ~EspNowTransport() override = default;

  bool init() override;
  bool send(MacAddress mac, const uint8_t* data, size_t len) override;
  bool broadcast(const uint8_t* data, size_t len) override;
  bool add_peer(MacAddress mac) override;
  void on_receive(std::function<void(MacAddress mac, const uint8_t* data, size_t len)> callback) override;

 private:
  static void recv_callback(const uint8_t* mac, const uint8_t* data, int len);

  static std::function<void(MacAddress, const uint8_t*, size_t)> receive_callback;
};

#endif  // ARDUINO