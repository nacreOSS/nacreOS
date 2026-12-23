#include "internal.h"
#include "memory/memory.h"

int test_memory_impl(void) {
  int before = test_failure_count();
  char data[5] = {0};
  char expected[5] = {1, 2, 3, 4, 5};
  memset(data, 1, sizeof(data));
  test_check("memory: memset", data[0] == 1 && data[4] == 1);
  data[0] = 1;
  data[1] = 2;
  data[2] = 3;
  data[3] = 4;
  data[4] = 5;
  test_check("memory: memcmp", memcmp(data, expected, sizeof(data)) == 0 &&
                                   memcmp(data, "abcde", sizeof(data)) != 0);
  char copied[sizeof(data)];
  test_check("memory: memcpy",
             memcpy(copied, data, sizeof(data)) == copied &&
                 memcmp(copied, expected, sizeof(copied)) == 0);
  return test_failure_count() != before;
}
