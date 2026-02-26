#include <unity.h>

void test_main_module_timer_strings();
void test_puzzle_modules_states();
void test_main_module_timer_stops_when_solved();
void test_puzzle_module_bomb_info_fetch();

void setUp(void) {}
void tearDown(void) {}

int main() {
  UNITY_BEGIN();
  RUN_TEST(test_main_module_timer_strings);
  RUN_TEST(test_main_module_timer_stops_when_solved);
  RUN_TEST(test_puzzle_modules_states);
  RUN_TEST(test_puzzle_module_bomb_info_fetch);
  return UNITY_END();
}