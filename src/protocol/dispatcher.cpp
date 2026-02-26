#include <protocol/dispatcher.h>

std::optional<Message> decodeMessage(MessageType type, const uint8_t* data, size_t len) {
  switch (type) {
    case MessageType::BOMB_INFO:
      return decodeAs<BombInfo>(data, len);
    case MessageType::BOMB_INFO_REQUEST:
      return decodeAs<BombInfoRequest>(data, len);
    case MessageType::SOLVE_ATTEMPT:
      return decodeAs<SolveAttempt>(data, len);
    case MessageType::SOLVE_ATTEMPT_ACK:
      return decodeAs<SolveAttemptAck>(data, len);
    case MessageType::START:
      return decodeAs<Start>(data, len);
    case MessageType::STARTING:
      return decodeAs<Starting>(data, len);
    case MessageType::STOP:
      return decodeAs<Stop>(data, len);
    case MessageType::HEARTBEAT:
      return decodeAs<Heartbeat>(data, len);
    case MessageType::HEARTBEAT_ACK:
      return decodeAs<HeartbeatAck>(data, len);
  }
  return std::nullopt;
}

Dispatcher::Dispatcher(ITransport& t) : transport(t) {}

void Dispatcher::on_data_recv(MacAddress mac, const uint8_t* data, size_t len) {
  MessageType type = static_cast<MessageType>(data[0]);
  auto optMessage = decodeMessage(type, data + 1, len - 1);
  if (!optMessage) return;
  Message& message = *optMessage;
  for (auto cb : callbacks) {
    cb(message, mac);
  }
}

bool Dispatcher::init() {
  transport.on_receive([this](MacAddress mac, const uint8_t* data, size_t len) {
    this->on_data_recv(mac, data, len);
  });
  return transport.init();
}

bool Dispatcher::add_peer(MacAddress mac) { return transport.add_peer(mac); }
