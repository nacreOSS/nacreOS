#include "internal.h"
#include "status.h"
#include "tasks/process.h"

int test_process_impl(void) {
  int before = test_failure_count();
  struct process *process = (struct process *)1;

  test_check("process: reject invalid slot",
             process_load_for_slot("0:/hello.txt", &process, -1) ==
                 -EINVARG &&
                 process_load_for_slot("0:/hello.txt", &process,
                                       NACREOS_MAX_PROCESSES) == -EINVARG &&
                 process == (struct process *)1);
  test_check("process: reject null arguments",
             process_load_for_slot(0, &process, 0) == -EINVARG &&
                 process_load_for_slot("0:/hello.txt", 0, 0) == -EINVARG);
  test_check("process: reject invalid process lookup",
             process_get(-1) == 0 &&
                 process_get(NACREOS_MAX_PROCESSES) == 0);

  return test_failure_count() != before;
}
