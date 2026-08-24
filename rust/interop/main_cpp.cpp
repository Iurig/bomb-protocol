// Cross-language interop proof.
//
// The real C++ MainModuleProtocol from bomb-protocol, talking to the Rust
// WorkerModuleProtocol over the actual wire format. Nothing is stubbed on
// either side: both encode and decode real frames, including the 76-byte
// ModuleIdentity with its padding byte.

#include <clock/interface.h>
#include <protocol/main_module_protocol.h>
#include <transport/interface.h>

#include <cstdio>
#include <cstring>
#include <string>

extern "C" {
void bomb_worker_init(uint8_t module_type, const uint8_t* repo, size_t repo_len);
void bomb_worker_set_time(uint64_t ms);
void bomb_worker_inject(const uint8_t* mac, const uint8_t* data, size_t len);
void bomb_worker_tick();
size_t bomb_worker_take_outgoing(uint8_t* dest_out, uint8_t* buf, size_t cap);
uint8_t bomb_worker_state();
void bomb_worker_solve();
uint8_t bomb_worker_poll_event(uint16_t* out_u16);
}

static const MacAddress MAIN_MAC{1, 2, 3, 4, 5, 6};
static const MacAddress WORKER_MAC{0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF};

static int failures = 0;
static void check(bool ok, const char* what) {
  std::printf("  [%s] %s\n", ok ? "ok" : "FAIL", what);
  if (!ok) failures++;
}

class TestClock : public IClock {
 public:
  unsigned long now = 0;
  unsigned long millis() const override { return now; }
  void set(unsigned long t) {
    now = t;
    bomb_worker_set_time(t);
  }
};

// Routes every C++ frame into the Rust worker, and pumps the worker's replies
// back into the C++ dispatcher.
class BridgeTransport : public ITransport {
 public:
  bool init() override { return true; }

  bool send(MacAddress mac, const uint8_t* data, size_t len) override {
    bomb_worker_inject(MAIN_MAC.data(), data, len);
    return true;
  }

  bool broadcast(const uint8_t* data, size_t len) override {
    bomb_worker_inject(MAIN_MAC.data(), data, len);
    return true;
  }

  bool add_peer(MacAddress) override { return true; }

  void on_receive(std::function<void(MacAddress, const uint8_t*, size_t)> cb) override { cb_ = cb; }

  // Delivers everything the Rust worker has queued into the C++ side.
  int pump() {
    uint8_t dest[6];
    uint8_t buf[250];
    int delivered = 0;
    size_t n;
    while ((n = bomb_worker_take_outgoing(dest, buf, sizeof(buf))) > 0) {
      if (cb_) cb_(WORKER_MAC, buf, n);
      delivered++;
    }
    return delivered;
  }

 private:
  std::function<void(MacAddress, const uint8_t*, size_t)> cb_;
};

int main() {
  const char* repo = "reinodovo-bomb/switches";
  bomb_worker_init(1 /* Puzzle */, reinterpret_cast<const uint8_t*>(repo), std::strlen(repo));

  TestClock clock;
  BridgeTransport transport;
  MainModuleProtocol main_module(transport, clock);
  main_module.init();

  std::printf("C++ MainModuleProtocol <-> Rust WorkerModuleProtocol\n\n");

  // --- discovery -----------------------------------------------------------
  std::printf("discovery\n");
  clock.set(0);
  main_module.tick();   // broadcasts Heartbeat
  bomb_worker_tick();   // worker connects, queues HeartbeatAck
  int delivered = transport.pump();

  check(delivered == 1, "worker answered the heartbeat");
  check(bomb_worker_state() == 1 /* Connected */, "worker reached Connected");

  auto modules = main_module.get_connected_modules();
  check(modules.size() == 1, "main module registered exactly one worker");
  if (modules.size() == 1) {
    // Everything below crossed the wire inside a 76-byte ModuleIdentity.
    check(modules[0].type == ModuleType::Puzzle, "module type survived the wire");
    check(std::string(modules[0].repo.data()) == repo, "repo string survived the wire");
    check(modules[0].manual_version.major == 0 && modules[0].manual_version.minor == 1 &&
              modules[0].manual_version.patch == 0,
          "manual version survived the wire (0.1.0)");
    check(modules[0].suggested_durations.easy_seconds == 30 &&
              modules[0].suggested_durations.hard_seconds == 12,
          "suggested durations survived the wire (30/12)");
  }

  // --- start ---------------------------------------------------------------
  std::printf("\nstart\n");
  main_module.set_manual_code_fetcher([]() -> uint16_t { return 1234; });
  main_module.start(3);

  main_module.tick();  // broadcasts Starting
  bomb_worker_tick();

  uint16_t code = 0;
  bool saw_code = false;
  for (uint8_t ev; (ev = bomb_worker_poll_event(&code)) != 0;) {
    if (ev == 1 /* manual code */) saw_code = true;
  }
  check(saw_code && code == 1234, "worker received manual code 1234");
  check(main_module.get_state() == MainModuleState::OnStartCountdown, "main is counting down");

  clock.set(3000);
  main_module.tick();  // countdown elapses, broadcasts Start
  bomb_worker_tick();

  check(main_module.get_state() == MainModuleState::Started, "main reached Started");
  check(bomb_worker_state() == 2 /* Started */, "worker reached Started");

  // --- solve ---------------------------------------------------------------
  std::printf("\nsolve\n");
  bomb_worker_solve();
  bomb_worker_tick();  // queues and sends the SolveAttempt
  transport.pump();    // main receives it

  check(bomb_worker_state() == 3 /* Solved */, "worker reached Solved");
  check(main_module.get_state() == MainModuleState::Stopped,
        "main stopped once every puzzle was solved");

  std::printf("\n%s (%d failures)\n", failures == 0 ? "ALL CHECKS PASSED" : "FAILURES", failures);
  return failures == 0 ? 0 : 1;
}
