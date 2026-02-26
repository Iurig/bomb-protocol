#include <modules/main_module.h>

#ifdef ARDUINO
#include <utils/arduino_defaults.h>
MainModule::MainModule() : MainModule(default_transport(), default_clock(), default_ota()) {}
#endif

MainModule::MainModule(ITransport& t, IClock& c, IOTA& ota)
    : protocol(MainModuleProtocol(t, c)), strikes(0), max_strikes(3), clock(c), ota(ota), timer(BombTimer(c)) {
  protocol.on_strike([&]() {
    strikes = std::min((uint8_t)(strikes + 1), max_strikes);
    if (strikes >= max_strikes)
      fail();
    else if (strike_callback)
      strike_callback();
  });
  protocol.on_fail([&]() {
    if (fail_callback) fail_callback();
  });
  protocol.set_bomb_info_fetcher([this]() -> BombInfo {
    return construct_bomb_info_partially();
  });
  protocol.set_manual_code_fetcher([this]() -> uint16_t {
    return manual_code;
  });
}

bool MainModule::setup() {
  if (ota.should_start()) {
    ota.start(APP_VERSION, "Main Module");
    return true;
  }
  return protocol.init();
}
void MainModule::update() {
  ota.update();
  if (ota.is_running()) return;
  if (get_state() == MainModuleState::Started && !timer.running()) timer.start();
  if (get_state() == MainModuleState::Stopped && timer.running()) timer.stop();
  if (timer.running() && !timer.has_timer_finished()) {
    timer.update(strikes);
    if (timer.has_timer_finished()) fail();
  }
  protocol.tick();
}

void MainModule::set_max_strikes(uint8_t s) { max_strikes = s; }
uint8_t MainModule::get_max_strikes() { return max_strikes; }

void MainModule::set_duration(unsigned long d) { timer.set_duration(d); }
unsigned long MainModule::get_duration() { return timer.get_duration(); }

void MainModule::set_manual_code(uint16_t c) { manual_code = c; }
uint16_t MainModule::get_manual_code() { return manual_code; }

uint8_t MainModule::get_strikes() { return strikes; }

MainModuleState MainModule::get_state() { return protocol.get_state(); }

void MainModule::start() { protocol.start(); }
void MainModule::stop() { protocol.stop(); }
void MainModule::reset() {
  strikes = 0;
  timer.reset();
  protocol.reset();
}

void MainModule::on_strike(StrikeCallback cb) { strike_callback = cb; }

void MainModule::on_fail(FailCallback cb) { fail_callback = cb; }

uint8_t MainModule::get_speed() { return timer.get_speed(strikes); }

unsigned long MainModule::get_time_to_next_second() { return timer.get_time_to_next_second(strikes); }
std::string MainModule::get_time_to_start_string() {
  return timer.get_time_to_start_string(clock.millis() + protocol.get_time_to_start());
}
std::string MainModule::get_time_string(bool show_millis) { return timer.get_time_string(show_millis); }

void MainModule::fail() {
  protocol.stop();
  if (fail_callback) fail_callback();
}

BombInfo MainModule::construct_bomb_info_partially() {
  BombInfo info;
  std::string time = get_time_string(true);
  strcpy(info.time, time.c_str());
  info.strikes = strikes;
  info.max_strikes = max_strikes;
  return info;
}