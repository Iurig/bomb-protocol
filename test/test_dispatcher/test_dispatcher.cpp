#include <protocol/dispatcher.h>
#include <unity.h>

#include <cstdio>

#include "../mocks/transport.h"

void test_send_and_receive() {
  MacAddress macA({1, 2, 3, 4, 5, 6});
  MacAddress macB({6, 5, 4, 3, 2, 1});

  MockTransport ta(macA);
  MockTransport tb(macB);

  Dispatcher a(ta);
  Dispatcher b(tb);

  TEST_ASSERT_TRUE(a.init());
  TEST_ASSERT_TRUE(b.init());

  bool received = false;

  b.on<BombInfoRequest>([&](const BombInfoRequest& msg, MacAddress mac) {
    received = true;
    TEST_ASSERT_EQUAL_MEMORY(macA.data(), mac.data(), 6);
  });

  BombInfoRequest msg;
  TEST_ASSERT_TRUE(a.send(msg, macB));

  TEST_ASSERT_TRUE(received);
}

void test_unknown_message_ignored() {
  MacAddress macA({1, 2, 3, 4, 5, 6});
  MacAddress macB({6, 5, 4, 3, 2, 1});

  MockTransport ta(macA);
  MockTransport tb(macB);

  Dispatcher a(ta);
  Dispatcher b(tb);

  a.init();
  b.init();

  bool called = false;

  b.on<BombInfoRequest>([&](const BombInfoRequest&, MacAddress) {
    called = true;
  });

  // garbage packet
  uint8_t data[2] = {0xFF, 0x00};
  ta.send(macB, data, sizeof(data));

  TEST_ASSERT_FALSE(called);
}

void setUp(void) {}
void tearDown(void) {}

int main() {
  UNITY_BEGIN();
  RUN_TEST(test_send_and_receive);
  RUN_TEST(test_unknown_message_ignored);
  return UNITY_END();
}