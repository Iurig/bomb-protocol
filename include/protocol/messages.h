#pragma once
#include <cstdlib>
#include <variant>

const int MAC_ADDRESS_SIZE = 18;

enum class ModuleType : uint8_t {
  Main,
  Puzzle,
  Needy,
  Spectator,
};

enum class MessageType : uint8_t {
  UNKNOWN,
  BOMB_INFO,
  BOMB_INFO_REQUEST,
  SOLVE_ATTEMPT,
  SOLVE_ATTEMPT_ACK,
  START,
  STARTING,
  STOP,
  HEARTBEAT,
  HEARTBEAT_ACK,
};

typedef struct BombInfo {
  static constexpr MessageType Type = MessageType::BOMB_INFO;
  char time[6];
  uint8_t strikes, max_strikes;
  uint8_t total_puzzle_modules, solved_puzzle_modules;
  uint8_t total_needy_modules;
} BombInfo;

typedef struct BombInfoRequest {
  static constexpr MessageType Type = MessageType::BOMB_INFO_REQUEST;
} BombInfoRequest;

typedef struct SolveAttempt {
  static constexpr MessageType Type = MessageType::SOLVE_ATTEMPT;
  uint8_t key;
  bool strike;
  bool fail;
} SolveAttempt;

typedef struct SolveAttemptAck {
  static constexpr MessageType Type = MessageType::SOLVE_ATTEMPT_ACK;
  uint8_t key;
} SolveAttemptAck;

typedef struct Start {
  static constexpr MessageType Type = MessageType::START;
  uint16_t manual_code;
} Start;

typedef struct Starting {
  static constexpr MessageType Type = MessageType::STARTING;
  uint16_t manual_code;
} Starting;

typedef struct Stop {
  static constexpr MessageType Type = MessageType::STOP;
} Stop;

typedef struct Heartbeat {
  static constexpr MessageType Type = MessageType::HEARTBEAT;
} Heartbeat;

typedef struct HeartbeatAck {
  static constexpr MessageType Type = MessageType::HEARTBEAT_ACK;
  ModuleType type;
} HeartbeatAck;

using Message = std::variant<BombInfo, BombInfoRequest, SolveAttempt, SolveAttemptAck, Start, Starting, Stop, Heartbeat,
                             HeartbeatAck>;
