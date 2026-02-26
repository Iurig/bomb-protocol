#pragma once
#include <ota/interface.h>
#include <protocol/worker_module_protocol.h>
#include <utils/status_light.h>

#ifndef MODULE_NAME
#define MODULE_NAME "Unknown"
#endif

enum class PuzzleModuleState {
  OTA,
  Discovery,
  Connected,
  Started,
  Solved,
  Stopped,
};

class PuzzleModule {
 private:
  WorkerModuleProtocol protocol;
  ManualCodeCallback manual_code_callback;

  IOTA& ota;
  StatusLight light;

 public:
#ifdef ARDUINO
  PuzzleModule(StatusLight);
#endif
  PuzzleModule(ITransport&, IClock&, IOTA&, StatusLight);
  bool setup();
  void update();

  PuzzleModuleState get_state();

  void solve();
  void strike();

  void on_manual_code(ManualCodeCallback);
  void on_start(StartCallback);
  void on_stop(StopCallback);
  void on_reset(ResetCallback);

  void with_bomb_info(BombInfoCallback);
};
