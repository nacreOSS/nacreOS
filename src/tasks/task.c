#include "task.h"

#include "memory/heap/kheap.h"
#include "memory/memory.h"
#include "process.h"
#include "status.h"

static struct task *current_task;
static struct task *task_head;
static struct task *task_tail;

static int task_init(struct task *task, struct process *process) {
  memset(task, 0, sizeof(*task));

  task->page_directory = paging_new_4gb(
      PAGING_IS_PRESENT | PAGING_IS_WRITEABLE | 0);
  if (!task->page_directory)
    return -ENOMEM;

  task->registers.ip = NACREOS_PROGRAM_VIRTUAL_ADDRESS;
  task->registers.cs = NACREOS_USER_CODE_SELECTOR;
  task->registers.flags = 0x202;
  task->registers.ss = NACREOS_USER_DATA_SELECTOR;
  task->registers.esp = NACREOS_PROGRAM_VIRTUAL_STACK_ADDRESS_START;
  task->process = process;
  return OK;
}

struct task *task_current(void) { return current_task; }

struct task *task_get_next(void) {
  if (!current_task)
    return task_head;

  return current_task->next ? current_task->next : task_head;
}

struct task *task_new(struct process *process) {
  struct task *task = kzalloc(sizeof(*task));
  if (!task)
    return 0;

  if (task_init(task, process) < 0) {
    kfree(task);
    return 0;
  }

  if (!task_head) {
    task_head = task;
    task_tail = task;
  } else {
    task->prev = task_tail;
    task_tail->next = task;
    task_tail = task;
  }

  return task;
}

static void task_list_remove(struct task *task) {
  struct task *next = task->next ? task->next : task_head;
  if (task->prev)
    task->prev->next = task->next;
  if (task->next)
    task->next->prev = task->prev;

  if (task == task_head)
    task_head = task->next;
  if (task == task_tail)
    task_tail = task->prev;

  if (task == current_task)
    current_task = (next == task) ? 0 : next;
}

int task_free(struct task *task) {
  if (!task)
    return -EINVARG;

  task_list_remove(task);
  paging_free_4gb(task->page_directory);
  kfree(task);
  return OK;
}

// Make this the running task and load its address space.
int task_switch(struct task *task) {
  if (!task)
    return -EINVARG;

  current_task = task;
  paging_switch(task->page_directory->directory_entry);
  return OK;
}
