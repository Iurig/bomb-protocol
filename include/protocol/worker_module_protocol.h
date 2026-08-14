#pragma once
#include <clock/interface.h>
#include <clock/timer.h>
#include <protocol/dispatcher.h>
#include <transport/interface.h>

#include <map>
#include <vector>

#ifndef MODULE_NAME
#define MODULE_NAME "Unknown"
#endif

#ifndef MODULE_REPO
#define MODULE_REPO "unknown"
#endif

#ifndef MANUAL_VERSION
#define MANUAL_VERSION "0.0.0"
#endif

#ifndef MODULE_DURATION_EASY_SECONDS
#define MODULE_DURATION_EASY_SECONDS 0
#endif

#ifndef MODULE_DURATION_HARD_SECONDS
#define MODULE_DURATION_HARD_SECONDS 0
#endif

const int HEARTBEAT_TIMEOUT_MS = 1000;
const int SEND_SOLVE_ATTEMPTS_TIMER_MS = 100;
const int FETCH_BOMB_INFO_TIMER_MS = 100;

using ManualCodeCallback = std::function<void(uint16_t)>;
using StartCallback = std::function<void()>;
using StopCallback = std::function<void()>;
using ResetCallback = std::function<void()>;
using BombInfoCallback = std::function<void(BombInfo)>;

enum class WorkerModuleState {
  Discovery,
  Connected,
  Started,
  Solved,
  Stopped,
};

class WorkerModuleProtocol {
 private:
  Dispatcher dispatcher;
  IClock& clock;
  ModuleIdentity identity;

  WorkerModuleState state;

  MacAddress main_module_mac;
  Timer heartbeat_timeout_timer, send_solve_attempts_timer, fetch_bomb_info_timer;

  uint8_t solve_attempt_key = 0;
  std::map<uint8_t, SolveAttempt> pending_solve_attempts;
  void queue_solve_attempt(bool, bool);
  void send_pending_solve_attempts();

  bool connect(MacAddress);

  void on_heartbeat_recv(const Heartbeat&, MacAddress);
  void on_solve_attempt_ack_recv(const SolveAttemptAck&, MacAddress);
  void on_start_recv(const Start&, MacAddress);
  void on_starting_recv(const Starting&, MacAddress);
  void on_stop_recv(const Stop&, MacAddress);
  void on_bomb_info_recv(const BombInfo&, MacAddress);

  void update_manual_code(uint16_t);
  uint16_t manual_code = -1;

  ManualCodeCallback manual_code_callback = nullptr;
  StartCallback start_callback = nullptr;
  StopCallback stop_callback = nullptr;
  ResetCallback reset_callback = nullptr;

  std::vector<BombInfoCallback> pending_bomb_info_calls;
  void fetch_bomb_info();

 public:
  WorkerModuleProtocol(ITransport&, IClock&, ModuleType);

  bool init();
  void tick();
  WorkerModuleState get_state();

  void solve();
  void strike();
  void fail();

  void on_manual_code(ManualCodeCallback);
  void on_start(StartCallback);
  void on_stop(StopCallback);
  void on_reset(ResetCallback);

  void with_bomb_info(BombInfoCallback);
};
