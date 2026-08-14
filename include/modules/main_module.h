#pragma once
#include <ble/interface.h>
#include <modules/bomb_timer.h>
#include <ota/interface.h>
#include <protocol/main_module_protocol.h>

class MainModule {
 private:
  MainModuleProtocol protocol;
  IClock& clock;
  uint8_t strikes, max_strikes;
  uint16_t manual_code;

  BombTimer timer;
  IOTA& ota;
  IBLEConfigServer& ble;

  StrikeCallback strike_callback;
  FailCallback fail_callback;

  void fail();

  BombInfo construct_bomb_info_partially();

 public:
#ifdef ARDUINO
  MainModule();
#endif
  MainModule(ITransport&, IClock&, IOTA&, IBLEConfigServer&);

  bool setup();
  void update();

  void set_duration(unsigned long);
  unsigned long get_duration();

  uint8_t get_strikes();

  uint8_t get_max_strikes();
  void set_max_strikes(uint8_t);

  void set_manual_code(uint16_t);
  uint16_t get_manual_code();

  MainModuleState get_state();

  std::vector<ModuleIdentity> get_connected_modules();

  void start();
  void stop();
  void reset();

  uint8_t get_speed();
  unsigned long get_time_to_next_second();
  std::string get_time_to_start_string();
  std::string get_time_string(bool);

  void on_strike(StrikeCallback cb);
  void on_fail(FailCallback cb);
};
