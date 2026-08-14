#include <protocol/worker_module_protocol.h>

#include <cstdio>

ManualVersion parse_manual_version(const char* version) {
  ManualVersion v{0, 0, 0};
  std::sscanf(version, "%hu.%hu.%hu", &v.major, &v.minor, &v.patch);
  return v;
}

WorkerModuleProtocol::WorkerModuleProtocol(ITransport& transport, IClock& c, ModuleType t)
    : clock(c),
      dispatcher(Dispatcher(transport)),
      identity(ModuleIdentity{t, MODULE_REPO, parse_manual_version(MANUAL_VERSION),
                              SuggestedDurations{MODULE_DURATION_EASY_SECONDS, MODULE_DURATION_HARD_SECONDS}}),
      state(WorkerModuleState::Discovery),
      heartbeat_timeout_timer(clock),
      send_solve_attempts_timer(clock),
      fetch_bomb_info_timer(clock) {
  heartbeat_timeout_timer.start(HEARTBEAT_TIMEOUT_MS);
  send_solve_attempts_timer.start(SEND_SOLVE_ATTEMPTS_TIMER_MS);
  fetch_bomb_info_timer.start(FETCH_BOMB_INFO_TIMER_MS);
}

bool WorkerModuleProtocol::init() {
  dispatcher.on<Heartbeat>([this](const Heartbeat& msg, MacAddress mac) {
    on_heartbeat_recv(msg, mac);
  });
  dispatcher.on<SolveAttemptAck>([this](const SolveAttemptAck& msg, MacAddress mac) {
    on_solve_attempt_ack_recv(msg, mac);
  });
  dispatcher.on<Start>([this](const Start& msg, MacAddress mac) {
    on_start_recv(msg, mac);
  });
  dispatcher.on<Starting>([this](const Starting& msg, MacAddress mac) {
    on_starting_recv(msg, mac);
  });
  dispatcher.on<Stop>([this](const Stop& msg, MacAddress mac) {
    on_stop_recv(msg, mac);
  });
  dispatcher.on<BombInfo>([this](const BombInfo& msg, MacAddress mac) {
    on_bomb_info_recv(msg, mac);
  });
  return dispatcher.init();
}

void WorkerModuleProtocol::tick() {
  if (state == WorkerModuleState::Connected && heartbeat_timeout_timer.check()) {
    state = WorkerModuleState::Discovery;
    heartbeat_timeout_timer.stop();
  }
  if (send_solve_attempts_timer.check()) {
    send_pending_solve_attempts();
  }
  if (fetch_bomb_info_timer.check()) {
    fetch_bomb_info();
  }
}

WorkerModuleState WorkerModuleProtocol::get_state() { return state; }

void WorkerModuleProtocol::queue_solve_attempt(bool strike, bool fail) {
  SolveAttempt s;
  s.key = solve_attempt_key++;
  s.strike = strike;
  s.fail = fail;
  pending_solve_attempts[s.key] = s;
  send_solve_attempts_timer.start(SEND_SOLVE_ATTEMPTS_TIMER_MS, true);
}

void WorkerModuleProtocol::send_pending_solve_attempts() {
  std::vector<SolveAttempt> to_send;
  for (auto& [key, attempt] : pending_solve_attempts) {
    to_send.emplace_back(attempt);
  }
  for (auto& attempt : to_send) {
    dispatcher.send(attempt, main_module_mac);
  }
}

void WorkerModuleProtocol::fetch_bomb_info() {
  if (pending_bomb_info_calls.empty()) return;
  dispatcher.send(BombInfoRequest{}, main_module_mac);
}

void WorkerModuleProtocol::solve() {
  queue_solve_attempt(false, false);
  state = WorkerModuleState::Solved;
}

void WorkerModuleProtocol::strike() {
  if (state != WorkerModuleState::Started) return;
  queue_solve_attempt(true, false);
}

void WorkerModuleProtocol::fail() {
  if (state != WorkerModuleState::Started) return;
  queue_solve_attempt(false, true);
}

void WorkerModuleProtocol::on_heartbeat_recv(const Heartbeat& _, MacAddress mac) {
  if (state == WorkerModuleState::Discovery)
    connect(mac);
  else if (state != WorkerModuleState::Connected) {
    state = WorkerModuleState::Connected;
    if (reset_callback) reset_callback();
  }
  if (mac == main_module_mac) {
    dispatcher.send<HeartbeatAck>(HeartbeatAck{identity}, mac);
    heartbeat_timeout_timer.start(HEARTBEAT_TIMEOUT_MS);
  }
}

void WorkerModuleProtocol::on_solve_attempt_ack_recv(const SolveAttemptAck& sa, MacAddress mac) {
  if (pending_solve_attempts.find(sa.key) == pending_solve_attempts.end()) return;
  pending_solve_attempts.erase(sa.key);
}

void WorkerModuleProtocol::on_start_recv(const Start& s, MacAddress mac) {
  // module can go from discovery directly to started in case of a restart
  if (state == WorkerModuleState::Discovery) connect(mac);
  if (state != WorkerModuleState::Connected) return;
  state = WorkerModuleState::Started;
  if (start_callback) start_callback();
  update_manual_code(s.manual_code);
}

void WorkerModuleProtocol::on_starting_recv(const Starting& s, MacAddress mac) {
  if (mac == main_module_mac) {
    heartbeat_timeout_timer.start(HEARTBEAT_TIMEOUT_MS);
  }
  update_manual_code(s.manual_code);
}

void WorkerModuleProtocol::on_stop_recv(const Stop& s, MacAddress mac) {
  if (state != WorkerModuleState::Started) return;
  state = WorkerModuleState::Stopped;
  if (stop_callback) stop_callback();
}

void WorkerModuleProtocol::on_bomb_info_recv(const BombInfo& info, MacAddress mac) {
  for (auto callback : pending_bomb_info_calls) callback(info);
  pending_bomb_info_calls.clear();
}

void WorkerModuleProtocol::update_manual_code(uint16_t code) {
  if (manual_code != code && manual_code_callback) {
    manual_code = code;
    manual_code_callback(manual_code);
  }
}

bool WorkerModuleProtocol::connect(MacAddress mac) {
  if (!dispatcher.add_peer(mac)) return false;
  state = WorkerModuleState::Connected;
  main_module_mac = mac;
  return true;
}

void WorkerModuleProtocol::on_manual_code(ManualCodeCallback callback) { manual_code_callback = callback; }
void WorkerModuleProtocol::on_start(StartCallback callback) { start_callback = callback; }
void WorkerModuleProtocol::on_stop(StopCallback callback) { stop_callback = callback; }
void WorkerModuleProtocol::on_reset(ResetCallback callback) { reset_callback = callback; }

void WorkerModuleProtocol::with_bomb_info(BombInfoCallback callback) {
  pending_bomb_info_calls.push_back(callback);
  fetch_bomb_info_timer.start(FETCH_BOMB_INFO_TIMER_MS, true);
}