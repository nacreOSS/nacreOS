#ifndef PROCESS_H
#define PROCESS_H

#include <stdint.h>

#include "config.h"
#include "task.h"

struct process {
  uint16_t id;
  char filename[NACREOS_MAX_PATH];
  struct task *task;
  void *allocations[NACREOS_MAX_PROGRAM_ALLOCATIONS];
  void *ptr;
  void *stack;
  uint32_t size;
};

struct process *process_current(void);
struct process *process_get(int process_id);
int process_load(const char *filename, struct process **process_out);
int process_load_for_slot(const char *filename, struct process **process_out,
                          int process_slot);

#endif
