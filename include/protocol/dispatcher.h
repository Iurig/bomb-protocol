#pragma once
#include <cstdio>
#include <cstring>
#include <functional>
#include <optional>

#include "protocol/messages.h"
#include "transport/interface.h"

#ifndef FIRMWARE_VERSION
#define FIRMWARE_VERSION "Unknown"
#endif

using MessageCallback = std::function<void(const Message&, MacAddress)>;

class Dispatcher {
 private:
  ITransport& transport;
  void on_data_recv(MacAddress, const uint8_t* data, size_t len);
  std::vector<MessageCallback> callbacks;

 public:
  Dispatcher(ITransport&);
  bool init();
  template <typename T>
  void on(std::function<void(const T&, MacAddress)> cb);
  template <typename T>
  bool send(const T&, MacAddress);
  template <typename T>
  bool broadcast(const T&);
  bool add_peer(MacAddress);
};

template <typename T>
std::optional<Message> decodeAs(const uint8_t* data, size_t len) {
  // Without this check a truncated frame memcpy's sizeof(T) bytes regardless of
  // how many actually arrived, reading past the end of the packet.
  if (len < sizeof(T)) return std::nullopt;
  T msg;
  std::memcpy(&msg, data, sizeof(T));
  return msg;
}

template <typename T>
void Dispatcher::on(std::function<void(const T&, MacAddress)> cb) {
  callbacks.emplace_back([cb = std::move(cb)](const Message& msg, MacAddress mac) {
    if (const T* m = std::get_if<T>(&msg)) cb(*m, mac);
  });
}

template <typename T>
bool Dispatcher::send(const T& msg, MacAddress mac) {
  constexpr MessageType type = T::Type;
  constexpr size_t payloadSize = sizeof(T);
  uint8_t buffer[payloadSize + 1];

  buffer[0] = static_cast<uint8_t>(type);
  std::memcpy(buffer + 1, &msg, payloadSize);

  return transport.send(mac, buffer, sizeof(buffer));
}

template <typename T>
bool Dispatcher::broadcast(const T& msg) {
  constexpr MessageType type = T::Type;
  constexpr size_t payloadSize = sizeof(T);
  uint8_t buffer[payloadSize + 1];

  buffer[0] = static_cast<uint8_t>(type);
  std::memcpy(buffer + 1, &msg, payloadSize);

  return transport.broadcast(buffer, sizeof(buffer));
}
