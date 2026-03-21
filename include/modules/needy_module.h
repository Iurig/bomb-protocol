#pragma once
#include <ota/interface.h>
#include <protocol/worker_module_protocol.h>
#include <utils/needy_display.h>

using TimerEndCallback = std::function<void()>;

enum class NeedyModuleState {
  OTA,
  Discovery,
  Connected,
  Started,
  Stopped,
};

class NeedyModule {
 private:
  WorkerModuleProtocol protocol;
  ManualCodeCallback manual_code_callback;

  NeedyDisplay display;
  IOTA& ota;

  Timer timer;
  TimerEndCallback timer_end_callback;

 public:
#ifdef ARDUINO
  NeedyModule(NeedyDisplay);
#endif
  NeedyModule(ITransport&, IClock&, IOTA&, NeedyDisplay);
  bool setup();
  void update();

  NeedyModuleState get_state();

  void strike();
  void fail();

  void on_manual_code(ManualCodeCallback);
  void on_start(StartCallback);
  void on_stop(StopCallback);
  void on_reset(ResetCallback);

  void with_bomb_info(BombInfoCallback);

  void set_time(unsigned long);
  unsigned long get_time_left();
  void on_timer_end(TimerEndCallback);
};
