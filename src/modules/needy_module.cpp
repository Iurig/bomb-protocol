#include <modules/needy_module.h>

const unsigned long SECOND = 1000;

#ifdef ARDUINO
#include <utils/arduino_defaults.h>
NeedyModule::NeedyModule(NeedyDisplay display)
    : NeedyModule(default_transport(), default_clock(), default_ota(), display) {}
#endif

NeedyModule::NeedyModule(ITransport& t, IClock& c, IOTA& ota, NeedyDisplay display)
    : protocol(WorkerModuleProtocol(t, c, ModuleType::Needy)), ota(ota), display(display), timer(c) {}

bool NeedyModule::setup() {
  if (ota.should_start()) {
    ota.start(FIRMWARE_VERSION, MODULE_NAME);
    return true;
  }
  display.setup();
  return protocol.init();
}
void NeedyModule::update() {
  ota.update();
  protocol.tick();
  if (timer.check()) {
    timer.stop();
    if (timer_end_callback) timer_end_callback();
  }
  if (!timer.running()) {
    display.off();
  } else {
    display.set((get_time_left() + (SECOND - 1)) / 1000);
  }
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

void NeedyModule::set_time(unsigned long time) { timer.start(time); }
unsigned long NeedyModule::get_time_left() {
  if (!timer.running()) return 0;
  return timer.time_to_next_trigger();
}
void NeedyModule::on_timer_end(TimerEndCallback cb) { timer_end_callback = cb; }