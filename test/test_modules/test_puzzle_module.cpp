#include <modules/main_module.h>
#include <modules/puzzle_module.h>
#include <unity.h>
#include <utils/status_light.h>

#include <cstdio>

#include "../mocks/ble.h"
#include "../mocks/clock.h"
#include "../mocks/ota.h"
#include "../mocks/transport.h"

void test_puzzle_modules_states() {
  MacAddress mac({1, 2, 3, 4, 5, 6});

  MockTransport t(mac);
  MockClock c;
  MockOTA ota;
  StatusLight light(0, 0, c, StatusLightType::CommonAnode);
  PuzzleModule a(t, c, ota, light);

  a.setup();
  a.update();
  TEST_ASSERT_EQUAL(PuzzleModuleState::Discovery, a.get_state());

  MacAddress mmac({4, 5, 6, 1, 2, 3});
  MockTransport mt(mmac);
  MockOTA mota;
  MockBLEConfigServer ble;
  MainModule main(mt, c, mota, ble);
  main.set_duration(10000);

  int expected_strikes = 1, strikes = 0;
  main.on_strike([&]() {
    strikes += 1;
  });

  main.setup();
  main.update();
  c.set_time(1000);
  main.update();
  a.update();

  TEST_ASSERT_EQUAL(PuzzleModuleState::Connected, a.get_state());

  main.start();
  c.set_time(5000);
  main.update();
  a.update();

  TEST_ASSERT_EQUAL(PuzzleModuleState::Started, a.get_state());

  a.strike();
  c.set_time(6000);
  a.update();
  main.update();

  TEST_ASSERT_EQUAL(MainModuleState::Started, main.get_state());
  TEST_ASSERT_EQUAL(PuzzleModuleState::Started, a.get_state());
  TEST_ASSERT_EQUAL(expected_strikes, strikes);
}

void test_puzzle_module_bomb_info_fetch() {
  MacAddress main_mac({4, 5, 6, 1, 2, 3});
  MacAddress puzzle_mac({1, 2, 3, 4, 5, 6});

  MockTransport main_transport(main_mac);
  MockTransport puzzle_transport(puzzle_mac);
  MockClock clock;
  MockOTA ota;
  StatusLight light(0, 0, clock, StatusLightType::CommonAnode);

  PuzzleModule puzzle(puzzle_transport, clock, ota, light);
  MockBLEConfigServer ble;
  MainModule main(main_transport, clock, ota, ble);

  uint8_t expected_max_strikes = 2;

  puzzle.setup();
  main.setup();
  main.set_duration(100000);
  main.set_max_strikes(expected_max_strikes);

  main.update();

  bool received_bomb_info = false;
  puzzle.with_bomb_info([&](const BombInfo& info) {
    TEST_ASSERT_EQUAL(expected_max_strikes, info.max_strikes);
    received_bomb_info = true;
  });

  puzzle.update();

  TEST_ASSERT_TRUE(received_bomb_info);
}