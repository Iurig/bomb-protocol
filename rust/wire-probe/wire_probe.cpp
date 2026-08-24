// Dumps the on-the-wire layout of every protocol message exactly as
// Dispatcher::send() would put it on the air: [type byte][raw struct bytes].
#include <protocol/messages.h>

#include <cstdio>
#include <cstring>

static void frame(const char* name, MessageType type, const void* payload, size_t n) {
  unsigned char buf[128];
  std::memset(buf, 0, sizeof(buf));
  buf[0] = static_cast<unsigned char>(type);
  std::memcpy(buf + 1, payload, n);
  std::printf("FRAME %-18s", name);
  for (size_t i = 0; i < n + 1; i++) std::printf(" %02x", buf[i]);
  std::printf("\n");
}

#define S(T) std::printf("STRUCT %-20s size=%-3zu align=%zu\n", #T, sizeof(T), alignof(T))
#define F(T, f) std::printf("FIELD  %-20s offset=%zu\n", #T "." #f, offsetof(T, f))

int main() {
  S(ManualVersion); F(ManualVersion, major); F(ManualVersion, minor); F(ManualVersion, patch);
  S(SuggestedDurations); F(SuggestedDurations, easy_seconds); F(SuggestedDurations, hard_seconds);
  S(ModuleIdentity);
  F(ModuleIdentity, type); F(ModuleIdentity, repo);
  F(ModuleIdentity, manual_version); F(ModuleIdentity, suggested_durations);
  S(BombInfo);
  F(BombInfo, time); F(BombInfo, strikes); F(BombInfo, max_strikes);
  F(BombInfo, total_puzzle_modules); F(BombInfo, solved_puzzle_modules); F(BombInfo, total_needy_modules);
  S(BombInfoRequest);
  S(SolveAttempt); F(SolveAttempt, key); F(SolveAttempt, strike); F(SolveAttempt, fail);
  S(SolveAttemptAck); F(SolveAttemptAck, key);
  S(Start); F(Start, manual_code);
  S(Starting); F(Starting, manual_code);
  S(Stop);
  S(Heartbeat);
  S(HeartbeatAck); F(HeartbeatAck, info);

  BombInfo bi; std::memset(&bi, 0, sizeof(bi));
  std::memcpy(bi.time, "01:23", 6);
  bi.strikes = 1; bi.max_strikes = 3;
  bi.total_puzzle_modules = 5; bi.solved_puzzle_modules = 2; bi.total_needy_modules = 1;
  frame("BombInfo", MessageType::BOMB_INFO, &bi, sizeof(bi));

  BombInfoRequest br; std::memset(&br, 0, sizeof(br));
  frame("BombInfoRequest", MessageType::BOMB_INFO_REQUEST, &br, sizeof(br));

  SolveAttempt sa; std::memset(&sa, 0, sizeof(sa));
  sa.key = 7; sa.strike = true; sa.fail = false;
  frame("SolveAttempt", MessageType::SOLVE_ATTEMPT, &sa, sizeof(sa));

  SolveAttemptAck ack; std::memset(&ack, 0, sizeof(ack));
  ack.key = 7;
  frame("SolveAttemptAck", MessageType::SOLVE_ATTEMPT_ACK, &ack, sizeof(ack));

  Start st; std::memset(&st, 0, sizeof(st)); st.manual_code = 0x1337;
  frame("Start", MessageType::START, &st, sizeof(st));

  Starting sg; std::memset(&sg, 0, sizeof(sg)); sg.manual_code = 0x1337;
  frame("Starting", MessageType::STARTING, &sg, sizeof(sg));

  Stop sp; std::memset(&sp, 0, sizeof(sp));
  frame("Stop", MessageType::STOP, &sp, sizeof(sp));

  Heartbeat hb; std::memset(&hb, 0, sizeof(hb));
  frame("Heartbeat", MessageType::HEARTBEAT, &hb, sizeof(hb));

  HeartbeatAck ha; std::memset(&ha, 0, sizeof(ha));
  ha.info.type = ModuleType::Puzzle;
  std::memcpy(ha.info.repo.data(), "reinodovo-bomb/switches", 23);
  ha.info.manual_version = ManualVersion{0, 1, 0};
  ha.info.suggested_durations = SuggestedDurations{30, 12};
  frame("HeartbeatAck", MessageType::HEARTBEAT_ACK, &ha, sizeof(ha));
}
