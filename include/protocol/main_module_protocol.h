#pragma once
#include <clock/interface.h>
#include <clock/timer.h>
#include <protocol/dispatcher.h>
#include <transport/interface.h>

#include <map>
#include <vector>

using StrikeCallback = std::function<void()>;
using FailCallback = std::function<void()>;
using BombInfoFetcher = std::function<BombInfo()>;
using ManualCodeFetcher = std::function<uint16_t()>;

const int MAX_MODULES = 15;
const int HEARTBEAT_TIMER_MS = 100;
const int STATE_PING_TIMER_MS = 100;
const int HEARTBEAT_ACK_TIMEOUT_MS = 1000;

enum class MainModuleState {
  Discovery,
  OnStartCountdown,
  Started,
  Stopped,
};

struct WorkerModuleData {
  MacAddress mac;
  ModuleIdentity info;
  bool solved;
  unsigned long last_heartbeat_answer;
};

class MainModuleProtocol {
 private:
  Dispatcher dispatcher;
  IClock& clock;

  Timer heartbeat_timer, state_ping_timer, start_countdown_timer;

  MainModuleState state;

  StrikeCallback strike_callback;
  FailCallback fail_callback;

  std::map<MacAddress, WorkerModuleData> worker_modules;
  void remove_timed_out_modules();

  void on_heartbeat_ack_recv(const HeartbeatAck&, MacAddress);
  void on_solve_attempt_recv(const SolveAttempt&, MacAddress);
  void on_bomb_info_request_recv(const BombInfoRequest&, MacAddress);

  bool is_solved();

  ManualCodeFetcher manual_code_fetcher;

  BombInfoFetcher bomb_info_fetcher;
  BombInfo construct_bomb_info();

 public:
  MainModuleProtocol(ITransport&, IClock&);
  bool init();
  void tick();
  MainModuleState get_state();
  void start(unsigned int countdown_seconds = 3);
  void stop();
  void fail();
  void reset();

  unsigned long get_time_to_start();

  std::vector<ModuleIdentity> get_connected_modules();

  void on_strike(StrikeCallback);
  void on_fail(FailCallback);
  void set_bomb_info_fetcher(BombInfoFetcher);
  void set_manual_code_fetcher(ManualCodeFetcher);
};
