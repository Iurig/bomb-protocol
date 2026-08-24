#pragma once
#include <array>
#include <cstdint>
#include <cstdlib>
#include <variant>

const int MAC_ADDRESS_SIZE = 18;
const int MODULE_REPO_MAX_LEN = 64;

enum class ModuleType : uint8_t {
  Main,
  Puzzle,
  Needy,
  Spectator,
};

struct ManualVersion {
  uint16_t major, minor, patch;
};

struct SuggestedDurations {
  uint16_t easy_seconds;
  uint16_t hard_seconds;
};

struct ModuleIdentity {
  ModuleType type;
  std::array<char, MODULE_REPO_MAX_LEN> repo;
  ManualVersion manual_version;
  SuggestedDurations suggested_durations;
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
  ModuleIdentity info;
} HeartbeatAck;

using Message = std::variant<BombInfo, BombInfoRequest, SolveAttempt, SolveAttemptAck, Start, Starting, Stop, Heartbeat,
                             HeartbeatAck>;
