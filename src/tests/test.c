#include "test.h"
#include "internal.h"
#include "terminal/console.h"

static int passed_count;
static int failed_count;
static const char *failures[64];

void test_check(const char *name, int passed) {
  if (passed)
    passed_count++;
  else {
    failed_count++;
    if (failed_count <= 64)
      failures[failed_count - 1] = name;
  }
}

int test_failure_count(void) { return failed_count; }

static void reset_results(void) {
  passed_count = 0;
  failed_count = 0;
}

static void print_results(void) {
  char count[11];
  terminal_print("nacreOS: ", TERMINAL_COLOR_LIGHT_MAGENTA);
  terminal_print("passed: ", TERMINAL_COLOR_GREEN);
  int n = passed_count, i = 0;

  do {
    count[i++] = '0' + n % 10;
    n /= 10;
  } while (n && i < 10);

  while (i) {
    char c[2] = {count[--i], 0};
    terminal_print(c, TERMINAL_COLOR_WHITE);
  }
  terminal_print("  failed: ", TERMINAL_COLOR_RED);

  n = failed_count;
  i = 0;
  do {
    count[i++] = '0' + n % 10;
    n /= 10;
  } while (n && i < 10);
  while (i) {
    char c[2] = {count[--i], 0};
    terminal_print(c, TERMINAL_COLOR_WHITE);
  }
  terminal_println("", TERMINAL_COLOR_WHITE);

  for (int j = 0; j < failed_count && j < 64; j++)
    terminal_test_result(failures[j], 0);
}

#define WRAP(name)                                                             \
  int test_##name(void) {                                                      \
    reset_results();                                                           \
    int result = test_##name##_impl();                                         \
    print_results();                                                           \
    return result;                                                             \
  }

WRAP(string)
WRAP(memory)
WRAP(pathparser)
WRAP(heap)
WRAP(kheap)
WRAP(disk)
WRAP(file)
WRAP(streamer)
WRAP(paging)
WRAP(status)
WRAP(terminal)
WRAP(process)

int test_all(void) {
  reset_results();
  test_string_impl();
  test_memory_impl();
  test_pathparser_impl();
  test_heap_impl();
  test_kheap_impl();
  test_disk_impl();
  test_file_impl();
  test_streamer_impl();
  test_paging_impl();
  test_status_impl();
  test_process_impl();
  // test_terminal_impl();

  print_results();
  return failed_count != 0;
}
