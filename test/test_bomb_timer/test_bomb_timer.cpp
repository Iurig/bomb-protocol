#include <modules/bomb_timer.h>
#include <unity.h>

#include <string>
#include <vector>

#include "../mocks/clock.h"

void test_remaining_time_string() {
  struct Test {
    unsigned long elapsed, duration;
    bool show_millis;
    std::string expected;
  };
  std::vector<Test> tests({
      {0, 1000, false, "00:01"},
      {1000, 1000, true, "00.00"},
      {0, 60000, true, "01:00"},
      {0, 1000, true, "01.00"},
      {0, 1599, true, "01.59"},
  });

  for (auto test : tests) {
    std::string actual = get_remaining_time_string(test.elapsed, test.duration, test.show_millis);
    TEST_ASSERT_EQUAL_STRING(test.expected.c_str(), actual.c_str());
  }
}

void test_get_time_string() {
  MockClock clock;
  BombTimer timer(clock);
  timer.set_duration(10000);
  clock.set_time(0);
  timer.start();
  timer.update(0);

  clock.set_time(5000);
  timer.update(0);

  std::string time_string = timer.get_time_string(false);
  TEST_ASSERT_EQUAL_STRING("00:05", time_string.c_str());
}

void test_get_time_to_start_string() {
  MockClock clock;
  BombTimer timer(clock);
  clock.set_time(0);

  unsigned long start_time = 5555;

  std::string time_string = timer.get_time_to_start_string(start_time);
  TEST_ASSERT_EQUAL_STRING("05.55", time_string.c_str());
}

void setUp(void) {}
void tearDown(void) {}

int main() {
  UNITY_BEGIN();
  RUN_TEST(test_remaining_time_string);
  RUN_TEST(test_get_time_string);
  RUN_TEST(test_get_time_to_start_string);
  return UNITY_END();
}