#include <modules/main_module.h>
#include <modules/puzzle_module.h>
#include <unity.h>

#include <cstdio>

#include "../mocks/ble.h"
#include "../mocks/clock.h"
#include "../mocks/ota.h"
#include "../mocks/transport.h"

void test_main_module_timer_strings() {
  MacAddress mac({1, 2, 3, 4, 5, 6});

  MockTransport t(mac);
  MockClock c;
  MockOTA ota;
  MockBLEConfigServer ble;
  MainModule a(t, c, ota, ble);

  a.setup();

  int fails = 0;
  a.on_fail([&]() {
    fails++;
  });

  unsigned long expected_duration = 61000;

  c.set_time(0);
  a.set_duration(expected_duration);
  a.start();
  c.set_time(3000);
  a.update();
  a.update();

  std::string time_string = a.get_time_string(true);
  TEST_ASSERT_EQUAL_STRING("01:01", time_string.c_str());

  c.set_time(53501);
  a.update();
  time_string = a.get_time_string(true);
  TEST_ASSERT_EQUAL_STRING("10.49", time_string.c_str());

  c.set_time(70000);
  a.update();
  a.update();
  TEST_ASSERT_EQUAL(MainModuleState::Stopped, a.get_state());
  TEST_ASSERT_EQUAL(1, fails);

  a.reset();
  TEST_ASSERT_EQUAL(MainModuleState::Discovery, a.get_state());
  TEST_ASSERT_EQUAL(expected_duration, a.get_duration());
  time_string = a.get_time_string(true);
  TEST_ASSERT_EQUAL_STRING("01:01", time_string.c_str());
}

void test_main_module_timer_stops_when_solved() {
  MacAddress mac({1, 2, 3, 4, 5, 6});

  MockTransport t(mac);
  MockClock c;
  MockOTA ota;
  MockBLEConfigServer ble;
  MainModule a(t, c, ota, ble);

  MacAddress mmac({0, 0, 0, 0, 0, 0});
  MockTransport tm(mmac);
  PuzzleModule module(tm, c, ota, StatusLight(0, 0, c, StatusLightType::CommonAnode));

  a.setup();
  module.setup();

  unsigned long expected_duration = 61000;

  c.set_time(0);
  a.set_duration(expected_duration);
  c.set_time(1000);
  a.update();
  a.start();
  c.set_time(4000);
  a.update();
  a.update();
  module.setup();

  std::string time_string = a.get_time_string(true);
  TEST_ASSERT_EQUAL_STRING("01:01", time_string.c_str());
  TEST_ASSERT_EQUAL(PuzzleModuleState::Started, module.get_state());

  c.set_time(5000);
  a.update();
  time_string = a.get_time_string(true);
  TEST_ASSERT_EQUAL_STRING("01:00", time_string.c_str());

  module.solve();
  module.update();
  a.update();

  c.set_time(10000);
  a.update();
  time_string = a.get_time_string(true);
  TEST_ASSERT_EQUAL_STRING("01:00", time_string.c_str());

  TEST_ASSERT_EQUAL(MainModuleState::Stopped, a.get_state());
}
