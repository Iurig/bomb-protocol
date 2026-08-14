#include <modules/puzzle_module.h>

#ifdef ARDUINO
#include <utils/arduino_defaults.h>
PuzzleModule::PuzzleModule(StatusLight light)
    : PuzzleModule(default_transport(), default_clock(), default_ota(), light) {}
#endif

PuzzleModule::PuzzleModule(ITransport& t, IClock& c, IOTA& ota, StatusLight light)
    : protocol(WorkerModuleProtocol(t, c, ModuleType::Puzzle)), ota(ota), light(light) {}

bool PuzzleModule::setup() {
  if (ota.should_start()) {
    ota.start(FIRMWARE_VERSION, MODULE_NAME);
    return true;
  }
  return protocol.init();
}
void PuzzleModule::update() {
  ota.update();
  if (ota.is_running()) {
    light.set_state(StatusLightState::OTA);
    light.update();
    return;
  }
  protocol.tick();
  PuzzleModuleState state = get_state();
  if (state == PuzzleModuleState::Discovery) light.set_state(StatusLightState::Connecting);
  if (state == PuzzleModuleState::Connected) light.set_state(StatusLightState::Connected);
  if (state == PuzzleModuleState::Solved) light.set_state(StatusLightState::Solved);
  light.update();
}

PuzzleModuleState PuzzleModule::get_state() {
  if (ota.is_running()) return PuzzleModuleState::OTA;
  switch (protocol.get_state()) {
    case WorkerModuleState::Discovery:
      return PuzzleModuleState::Discovery;
    case WorkerModuleState::Connected:
      return PuzzleModuleState::Connected;
    case WorkerModuleState::Solved:
      return PuzzleModuleState::Solved;
    case WorkerModuleState::Started:
      return PuzzleModuleState::Started;
    case WorkerModuleState::Stopped:
      return PuzzleModuleState::Stopped;
  }
  return PuzzleModuleState::Stopped;
}

void PuzzleModule::solve() {
  protocol.solve();
  light.set_state(StatusLightState::Solved);
}
void PuzzleModule::strike() {
  protocol.strike();
  light.set_state(StatusLightState::Strike);
}

void PuzzleModule::on_manual_code(ManualCodeCallback cb) { protocol.on_manual_code(cb); }
void PuzzleModule::on_start(StartCallback cb) {
  protocol.on_start([this, cb]() {
    light.set_state(StatusLightState::Idle);
    cb();
  });
}
void PuzzleModule::on_stop(StopCallback cb) { protocol.on_stop(cb); }
void PuzzleModule::on_reset(ResetCallback cb) { protocol.on_reset(cb); }

void PuzzleModule::with_bomb_info(BombInfoCallback cb) { protocol.with_bomb_info(cb); }