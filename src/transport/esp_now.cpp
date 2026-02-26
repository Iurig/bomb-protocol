#ifdef ARDUINO
#include <transport/esp_now.h>

std::function<void(MacAddress, const uint8_t*, size_t)> EspNowTransport::receive_callback = nullptr;

EspNowTransport::EspNowTransport() {}

bool EspNowTransport::init() {
  WiFi.mode(WIFI_STA);
  WiFi.disconnect();

  if (esp_now_init() != ESP_OK) {
    return false;
  }

  esp_now_peer_info_t peer{};
  memset(&peer, 0, sizeof(peer));
  uint8_t broadcast_mac[6] = {0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF};
  memcpy(peer.peer_addr, broadcast_mac, 6);
  peer.channel = 0;
  peer.encrypt = false;
  if (!esp_now_is_peer_exist(broadcast_mac)) {
    esp_now_add_peer(&peer);
  }

  esp_now_register_recv_cb(recv_callback);
  return true;
}

bool EspNowTransport::send(MacAddress mac, const uint8_t* data, size_t len) {
  return esp_now_send(mac.data(), data, len) == ESP_OK;
}

bool EspNowTransport::broadcast(const uint8_t* data, size_t len) {
  uint8_t broadcast_mac[6] = {0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF};
  return esp_now_send(broadcast_mac, data, len) == ESP_OK;
}

bool EspNowTransport::add_peer(MacAddress mac) {
  esp_now_peer_info_t peer{};
  memcpy(peer.peer_addr, mac.data(), 6);
  peer.channel = 0;  // current channel
  peer.encrypt = false;

  if (esp_now_is_peer_exist(mac.data())) {
    return true;
  }

  return esp_now_add_peer(&peer) == ESP_OK;
}

void EspNowTransport::on_receive(std::function<void(MacAddress, const uint8_t*, size_t)> callback) {
  receive_callback = callback;
}

void EspNowTransport::recv_callback(const uint8_t* m, const uint8_t* data, int len) {
  if (!receive_callback) return;

  MacAddress mac;
  memcpy(mac.data(), m, 6);

  receive_callback(mac, data, len);
}

#endif  // ARDUINO