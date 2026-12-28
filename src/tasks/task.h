#ifndef TASK_H
#define TASK_H

#include "config.h"
#include "memory/paging/paging.h"

struct process;

struct task_registers {
  uint32_t edi;
  uint32_t esi;
  uint32_t ebp;
  uint32_t ebx;
  uint32_t edx;
  uint32_t ecx;
  uint32_t eax;

  uint32_t ip;
  uint32_t cs;
  uint32_t flags;
  uint32_t esp;
  uint32_t ss;
};

struct task {
  struct paging_4gb_chunk *page_directory;
  struct task_registers registers;
  struct process *process;
  struct task *next;
  struct task *prev;
};

struct task *task_new(struct process *process);
struct task *task_current(void);
struct task *task_get_next(void);
int task_switch(struct task *task);
int task_free(struct task *task);

// Defined in task.asm: loads the registers and enters Ring 3. Never returns.
void task_enter_user(const struct task_registers *registers);

#endif