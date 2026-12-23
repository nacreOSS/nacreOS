#include "internal.h"
#include "terminal/console.h"

int test_terminal_impl(void) {
  int before = test_failure_count();
  terminal_print("terminal: print probe", TERMINAL_COLOR_WHITE);
  terminal_println("; println probe", TERMINAL_COLOR_WHITE);
  terminal_status_message("terminal status probe");
  terminal_error_message("terminal error probe");
  test_check("terminal output probes (inspect VGA)", 1);
  return test_failure_count() != before;
}
