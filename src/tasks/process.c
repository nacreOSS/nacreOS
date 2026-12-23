#include "process.h"

#include "fs/file.h"
#include "memory/heap/kheap.h"
#include "memory/memory.h"
#include "memory/paging/paging.h"
#include "status.h"
#include "string/string.h"

static struct process *current_process;
static struct process *processes[NACREOS_MAX_PROCESSES];

static void process_init(struct process *process) {
  memset(process, 0, sizeof(*process));
}

struct process *process_current(void) { return current_process; }

struct process *process_get(int process_id) {
  if (process_id < 0 || process_id >= NACREOS_MAX_PROCESSES)
    return 0;
  return processes[process_id];
}

static int process_load_binary(const char *filename, struct process *process) {
  int fd = fopen(filename, "r");
  if (fd < 0)
    return fd;

  struct file_stat stat;
  int res = fstat(fd, &stat);
  if (res < 0)
    goto out_close;
  if (stat.filesize == 0) {
    res = -EIO;
    goto out_close;
  }

  void *program_data = kzalloc(stat.filesize);
  if (!program_data) {
    res = -ENOMEM;
    goto out_close;
  }

  if (fread(program_data, stat.filesize, 1, fd) != 1) {
    kfree(program_data);
    res = -EIO;
    goto out_close;
  }

  process->ptr = program_data;
  process->size = stat.filesize;
  res = 0;

out_close:
  {
    int close_res = fclose(fd);
    if (res == 0 && close_res < 0)
      res = close_res;
  }
  return res;
}

static int process_load_data(const char *filename, struct process *process) {
  return process_load_binary(filename, process);
}

static int process_map_binary(struct process *process) {
  void *phys_end =
      paging_align_address((void *)((uint32_t)process->ptr + process->size));
  return paging_map_to(
      process->task->page_directory->directory_entry,
      (void *)NACREOS_PROGRAM_VIRTUAL_ADDRESS, process->ptr, phys_end,
      PAGING_IS_PRESENT | PAGING_ACCESS_FROM_ALL | PAGING_IS_WRITEABLE);
}

static int process_map_stack(struct process *process) {
  void *phys_end = paging_align_address(
      (void *)((uint32_t)process->stack + NACREOS_USER_PROGRAM_STACK_SIZE));
  return paging_map_to(process->task->page_directory->directory_entry,
                       (void *)NACREOS_PROGRAM_VIRTUAL_STACK_ADDRESS_END,
                       process->stack, phys_end,
                       PAGING_IS_PRESENT | PAGING_ACCESS_FROM_ALL |
                           PAGING_IS_WRITEABLE);
}

static int process_map_memory(struct process *process) {
  int res = process_map_binary(process);
  if (res < 0)
    return res;
  return process_map_stack(process);
}

static void process_release(struct process *process) {
  if (!process)
    return;
  if (process->task) {
    task_free(process->task);
    process->task = 0;
  }
  if (process->ptr)
    kfree(process->ptr);
  if (process->stack)
    kfree(process->stack);
  for (int i = 0; i < NACREOS_MAX_PROGRAM_ALLOCATIONS; i++) {
    if (process->allocations[i])
      kfree(process->allocations[i]);
  }
  kfree(process);
}

int process_load_for_slot(const char *filename, struct process **process_out,
                          int process_slot) {
  if (!filename || !process_out || process_slot < 0 ||
      process_slot >= NACREOS_MAX_PROCESSES)
    return -EINVARG;
  *process_out = 0;
  if (processes[process_slot])
    return -EISTKN;

  struct process *process = kzalloc(sizeof(*process));
  if (!process)
    return -ENOMEM;
  process_init(process);

  int res = process_load_data(filename, process);
  if (res < 0)
    goto fail;

  process->stack = kzalloc(NACREOS_USER_PROGRAM_STACK_SIZE);
  if (!process->stack) {
    res = -ENOMEM;
    goto fail;
  }
  strncpy(process->filename, filename, sizeof(process->filename));
  process->id = (uint16_t)process_slot;

  process->task = task_new(process);
  if (!process->task) {
    res = -ENOMEM;
    goto fail;
  }

  res = process_map_memory(process);
  if (res < 0)
    goto fail;

  processes[process_slot] = process;
  *process_out = process;
  return 0;

fail:
  process_release(process);
  return res;
}

static int process_get_free_slot(void) {
  for (int i = 0; i < NACREOS_MAX_PROCESSES; i++) {
    if (!processes[i])
      return i;
  }
  return -EISTKN;
}

int process_load(const char *filename, struct process **process_out) {
  int slot = process_get_free_slot();
  if (slot < 0)
    return slot;
  return process_load_for_slot(filename, process_out, slot);
}
