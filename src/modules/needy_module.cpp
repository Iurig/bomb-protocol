#include <modules/needy_module.h>

#ifdef ARDUINO
#include <utils/arduino_defaults.h>
NeedyModule::NeedyModule(NeedyDisplay display)
    : NeedyModule(default_transport(), default_clock(), default_ota(), display) {}
#endif

NeedyModule::NeedyModule(ITransport& t, IClock& c, IOTA& ota, NeedyDisplay display)
    : protocol(WorkerModuleProtocol(t, c, ModuleType::Needy)), ota(ota), display(display) {}

bool NeedyModule::setup() {
  if (ota.should_start()) {
    ota.start(APP_VERSION, MODULE_NAME);
    return true;
  }
  display.setup();
  return protocol.init();
}
void NeedyModule::update() {
  ota.update();
  protocol.tick();
  display.update();
}

NeedyModuleState NeedyModule::get_state() {
  if (ota.is_running()) return NeedyModuleState::OTA;
  switch (protocol.get_state()) {
    case WorkerModuleState::Discovery:
      return NeedyModuleState::Discovery;
    case WorkerModuleState::Connected:
      return NeedyModuleState::Connected;
    case WorkerModuleState::Started:
      return NeedyModuleState::Started;
    case WorkerModuleState::Stopped:
      return NeedyModuleState::Stopped;
  }
  return NeedyModuleState::Stopped;
}

void NeedyModule::fail() { protocol.fail(); }
void NeedyModule::strike() { protocol.strike(); }

void NeedyModule::on_manual_code(ManualCodeCallback cb) { protocol.on_manual_code(cb); }
void NeedyModule::on_start(StartCallback cb) { protocol.on_start(cb); }
void NeedyModule::on_stop(StopCallback cb) { protocol.on_stop(cb); }
void NeedyModule::on_reset(ResetCallback cb) { protocol.on_reset(cb); }

void NeedyModule::with_bomb_info(BombInfoCallback cb) { protocol.with_bomb_info(cb); }

void NeedyModule::set_timer_seconds(unsigned long seconds) { display.set_timer_seconds(seconds); }
unsigned long NeedyModule::get_timer_milliseconds() { return display.get_timer_milliseconds(); }
void NeedyModule::on_timer_end(TimerEndCallback cb) { display.on_timer_end(cb); }