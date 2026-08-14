#include <protocol/main_module_protocol.h>
#include <protocol/worker_module_protocol.h>
#include <unity.h>

#include <cstdio>

#include "../mocks/clock.h"
#include "../mocks/transport.h"

void test_main_module_starts_in_discovery() {
  MacAddress mac({1, 2, 3, 4, 5, 6});

  MockTransport t(mac);
  MockClock c;
  MainModuleProtocol a(t, c);
  TEST_ASSERT_TRUE(a.get_state() == MainModuleState::Discovery);
}

void test_heartbeat_on_discovery() {
  MacAddress macA({1, 2, 3, 4, 5, 6});
  MacAddress macB({6, 5, 4, 3, 2, 1});

  MockTransport ta(macA);
  MockTransport tb(macB);
  MockClock c;
  MainModuleProtocol a(ta, c);
  WorkerModuleProtocol b(tb, c, ModuleType::Puzzle);
  a.init();
  b.init();

  int expected_heartbeat_count = 3;
  int heartbeat_ack_count = 0;
  int heartbeat_count = 0;
  ta.on_receive([&](MacAddress mac, const uint8_t* data, size_t len) {
    if (MessageType(data[0]) == MessageType::HEARTBEAT_ACK) {
      heartbeat_ack_count++;
    }
  });
  tb.on_receive([&](MacAddress mac, const uint8_t* data, size_t len) {
    if (MessageType(data[0]) == MessageType::HEARTBEAT) {
      heartbeat_count++;
    }
  });

  a.tick();
  for (int i = 1; i <= expected_heartbeat_count; i++) {
    c.set_time(i * HEARTBEAT_TIMER_MS - 1);
    a.tick();
  }

  TEST_ASSERT_EQUAL_INT(expected_heartbeat_count, heartbeat_count);
  TEST_ASSERT_EQUAL_INT(expected_heartbeat_count, heartbeat_ack_count);

  std::vector<ModuleIdentity> modules = a.get_connected_modules();
  TEST_ASSERT_EQUAL(1, modules.size());
  TEST_ASSERT_TRUE(ModuleType::Puzzle == modules[0].type);
  TEST_ASSERT_EQUAL_STRING("unknown", modules[0].repo.data());
  TEST_ASSERT_EQUAL(0, modules[0].manual_version.major);
  TEST_ASSERT_EQUAL(0, modules[0].manual_version.minor);
  TEST_ASSERT_EQUAL(0, modules[0].manual_version.patch);
  TEST_ASSERT_EQUAL(0, modules[0].suggested_durations.easy_seconds);
  TEST_ASSERT_EQUAL(0, modules[0].suggested_durations.hard_seconds);
}

void test_state_lifecycle() {
  MacAddress macA({1, 2, 3, 4, 5, 6});
  MacAddress macB({6, 5, 4, 3, 2, 1});
  MacAddress macC({4, 5, 6, 1, 2, 3});
  MacAddress macD({3, 2, 1, 6, 5, 4});

  MockTransport ta(macA);
  MockTransport tb(macB);
  MockTransport tc(macC);
  MockTransport* td = new MockTransport(macD);

  MockClock c;
  MainModuleProtocol m(ta, c);
  WorkerModuleProtocol p1(tb, c, ModuleType::Puzzle);
  WorkerModuleProtocol p2(tc, c, ModuleType::Puzzle);
  WorkerModuleProtocol p3(*td, c, ModuleType::Needy);

  m.init();
  p1.init();
  p2.init();
  p3.init();

  int strikes = 0;
  m.on_strike([&]() {
    strikes++;
  });

  bool failed = false;
  m.on_fail([&]() {
    failed = true;
  });

  uint16_t expected_manual_code = 1234;
  m.set_manual_code_fetcher([&]() {
    return expected_manual_code;
  });
  p1.on_manual_code([&](uint16_t manual_code) {
    TEST_ASSERT_EQUAL(expected_manual_code, manual_code);
  });

  TEST_ASSERT_EQUAL(MainModuleState::Discovery, m.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Discovery, p1.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Discovery, p2.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Discovery, p3.get_state());

  c.set_time(HEARTBEAT_TIMER_MS);
  m.tick();

  TEST_ASSERT_EQUAL(MainModuleState::Discovery, m.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Connected, p1.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Connected, p2.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Connected, p3.get_state());

  // simulates p3 going out of range
  delete td;

  c.set_time(5000);

  p3.tick();
  TEST_ASSERT_EQUAL(WorkerModuleState::Discovery, p3.get_state());

  m.tick();
  m.start();
  c.set_time(7000);

  m.tick();
  p1.tick();
  p2.tick();

  TEST_ASSERT_EQUAL(MainModuleState::OnStartCountdown, m.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Connected, p1.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Connected, p2.get_state());

  c.set_time(10000);
  m.tick();

  TEST_ASSERT_EQUAL(MainModuleState::Started, m.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Started, p1.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Started, p2.get_state());

  p1.solve();
  TEST_ASSERT_EQUAL(WorkerModuleState::Solved, p1.get_state());
  p1.tick();

  TEST_ASSERT_EQUAL(0, strikes);
  p2.strike();
  p2.tick();
  TEST_ASSERT_EQUAL(1, strikes);

  c.set_time(20000);

  TEST_ASSERT_FALSE(failed);
  p1.fail();
  p1.tick();
  TEST_ASSERT_FALSE(failed);

  TEST_ASSERT_FALSE(failed);
  p2.fail();
  p2.tick();
  TEST_ASSERT_TRUE(failed);

  TEST_ASSERT_EQUAL(MainModuleState::Stopped, m.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Solved, p1.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Started, p2.get_state());

  m.tick();

  TEST_ASSERT_EQUAL(MainModuleState::Stopped, m.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Solved, p1.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Stopped, p2.get_state());

  m.reset();
  m.tick();

  TEST_ASSERT_EQUAL(MainModuleState::Discovery, m.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Connected, p1.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Connected, p2.get_state());
}

void test_stops_when_all_puzzles_are_solved() {
  MacAddress macA({1, 2, 3, 4, 5, 6});
  MacAddress macB({6, 5, 4, 3, 2, 1});
  MacAddress macC({4, 5, 6, 1, 2, 3});
  MacAddress macD({3, 2, 1, 6, 5, 4});

  MockTransport ta(macA);
  MockTransport tb(macB);
  MockTransport tc(macC);
  MockTransport td(macD);

  MockClock c;
  MainModuleProtocol m(ta, c);
  WorkerModuleProtocol p1(tb, c, ModuleType::Puzzle);
  WorkerModuleProtocol p2(tc, c, ModuleType::Puzzle);
  WorkerModuleProtocol p3(td, c, ModuleType::Needy);

  m.init();
  p1.init();
  p2.init();
  p3.init();

  c.set_time(HEARTBEAT_TIMER_MS);
  m.tick();

  TEST_ASSERT_EQUAL(WorkerModuleState::Connected, p1.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Connected, p2.get_state());
  TEST_ASSERT_EQUAL(WorkerModuleState::Connected, p3.get_state());

  m.start();
  c.set_time(5000);
  m.tick();

  TEST_ASSERT_EQUAL(MainModuleState::Started, m.get_state());

  p1.solve();
  p2.solve();
  p1.tick();
  p2.tick();
  m.tick();

  TEST_ASSERT_EQUAL(MainModuleState::Stopped, m.get_state());
}

void setUp(void) {}
void tearDown(void) {}

int main() {
  UNITY_BEGIN();
  RUN_TEST(test_main_module_starts_in_discovery);
  RUN_TEST(test_heartbeat_on_discovery);
  RUN_TEST(test_state_lifecycle);
  RUN_TEST(test_stops_when_all_puzzles_are_solved);
  return UNITY_END();
}