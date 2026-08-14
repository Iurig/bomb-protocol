#include <protocol/main_module_protocol.h>

MainModuleProtocol::MainModuleProtocol(ITransport& t, IClock& c)
    : state(MainModuleState::Discovery),
      clock(c),
      heartbeat_timer(Timer(clock)),
      state_ping_timer(Timer(clock)),
      start_countdown_timer(Timer(clock)),
      dispatcher(Dispatcher(t)) {
  heartbeat_timer.start(HEARTBEAT_TIMER_MS, true);
}

bool MainModuleProtocol::init() {
  dispatcher.on<HeartbeatAck>([this](const HeartbeatAck& msg, MacAddress mac) {
    on_heartbeat_ack_recv(msg, mac);
  });
  dispatcher.on<SolveAttempt>([this](const SolveAttempt& msg, MacAddress mac) {
    on_solve_attempt_recv(msg, mac);
  });
  dispatcher.on<BombInfoRequest>([this](const BombInfoRequest& msg, MacAddress mac) {
    on_bomb_info_request_recv(msg, mac);
  });
  return dispatcher.init();
}

void MainModuleProtocol::tick() {
  if (heartbeat_timer.check()) {
    dispatcher.broadcast<Heartbeat>(Heartbeat{});
    remove_timed_out_modules();
  }
  if (start_countdown_timer.check()) {
    state = MainModuleState::Started;
    start_countdown_timer.stop();
    state_ping_timer.start(STATE_PING_TIMER_MS, true);
  }
  if (state_ping_timer.check()) {
    uint16_t manual_code = 0;
    if (manual_code_fetcher) manual_code = manual_code_fetcher();
    switch (state) {
      case MainModuleState::OnStartCountdown:
        dispatcher.broadcast<Starting>(Starting{manual_code});
        break;
      case MainModuleState::Started:
        dispatcher.broadcast<Start>(Start{manual_code});
        break;
      case MainModuleState::Stopped:
        dispatcher.broadcast<Stop>(Stop{});
        break;
    }
  }
}

MainModuleState MainModuleProtocol::get_state() { return state; }

void MainModuleProtocol::start(unsigned int countdown_seconds) {
  heartbeat_timer.stop();
  state = MainModuleState::OnStartCountdown;
  start_countdown_timer.start(countdown_seconds * 1000U);
  state_ping_timer.start(STATE_PING_TIMER_MS, true);
  remove_timed_out_modules();
  for (auto data : worker_modules) {
    dispatcher.add_peer(data.first);
  }
}

void MainModuleProtocol::remove_timed_out_modules() {
  std::vector<MacAddress> timed_out_modules;
  for (auto data : worker_modules) {
    if (data.second.last_heartbeat_answer + HEARTBEAT_ACK_TIMEOUT_MS < clock.millis()) {
      timed_out_modules.emplace_back(data.first);
      continue;
    }
  }
  for (auto mac : timed_out_modules) {
    worker_modules.erase(mac);
  }
}

void MainModuleProtocol::on_heartbeat_ack_recv(const HeartbeatAck& ack, MacAddress mac) {
  if (state != MainModuleState::Discovery) return;
  if (worker_modules.find(mac) != worker_modules.end()) {
    worker_modules[mac].info = ack.info;
    worker_modules[mac].last_heartbeat_answer = clock.millis();
    return;
  }
  worker_modules[mac] = WorkerModuleData{mac, ack.info, false, clock.millis()};
}

void MainModuleProtocol::on_solve_attempt_recv(const SolveAttempt& sa, MacAddress mac) {
  if (state != MainModuleState::Started) return;
  if (sa.strike) {
    if (strike_callback) strike_callback();
  } else if (sa.fail) {
    stop();
    if (fail_callback) fail_callback();
  } else if (worker_modules.find(mac) != worker_modules.end()) {
    worker_modules[mac].solved = true;
    if (is_solved()) stop();
  }
  dispatcher.send(SolveAttemptAck{sa.key}, mac);
}

void MainModuleProtocol::on_bomb_info_request_recv(const BombInfoRequest& req, MacAddress mac) {
  BombInfo res = construct_bomb_info();
  dispatcher.send(res, mac);
}

void MainModuleProtocol::stop() {
  state = MainModuleState::Stopped;
  state_ping_timer.start(STATE_PING_TIMER_MS, true);
}

void MainModuleProtocol::reset() {
  state = MainModuleState::Discovery;
  worker_modules.clear();
  state_ping_timer.stop();
  heartbeat_timer.start(HEARTBEAT_TIMER_MS, true);
}

void MainModuleProtocol::on_strike(StrikeCallback cb) { strike_callback = cb; }

void MainModuleProtocol::on_fail(FailCallback cb) { fail_callback = cb; }

void MainModuleProtocol::set_manual_code_fetcher(ManualCodeFetcher fetcher) { manual_code_fetcher = fetcher; }

void MainModuleProtocol::set_bomb_info_fetcher(BombInfoFetcher fetcher) { bomb_info_fetcher = fetcher; }

BombInfo MainModuleProtocol::construct_bomb_info() {
  BombInfo info;
  if (!bomb_info_fetcher) return info;
  info = bomb_info_fetcher();
  info.total_puzzle_modules = info.total_needy_modules = info.solved_puzzle_modules = 0;
  for (auto [_, module] : worker_modules) {
    switch (module.info.type) {
      case ModuleType::Puzzle:
        info.total_puzzle_modules++;
        if (module.solved) info.solved_puzzle_modules++;
        break;
      case ModuleType::Needy:
        info.total_needy_modules++;
        break;
    }
  }
  return info;
}

bool MainModuleProtocol::is_solved() {
  for (auto [_, worker] : worker_modules) {
    if (worker.info.type == ModuleType::Puzzle && !worker.solved) return false;
  }
  return true;
}

unsigned long MainModuleProtocol::get_time_to_start() { return start_countdown_timer.time_to_next_trigger(); }

std::vector<ModuleIdentity> MainModuleProtocol::get_connected_modules() {
  std::vector<ModuleIdentity> modules;
  for (auto& [_, worker] : worker_modules) {
    modules.push_back(worker.info);
  }
  return modules;
}