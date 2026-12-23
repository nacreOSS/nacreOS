#include "kernel.h"
#include "disk/disk.h"
#include "fs/file.h"
#include "idt/idt.h"
#include "memory/heap/kheap.h"
#include "memory/paging/paging.h"
#include "terminal/console.h"
#include "terminal/framebuffer_terminal.h"
#include "tasks/tss.h"
#include "tests/test.h"

static struct paging_4gb_chunk *kernel_chunk = 0;

void kernel_panic(const char *message) {
  terminal_error_message(message);
  exception_halt();
}

/// Kernel ///
void kernel_main() {
  terminal_initialize();
  tss_init(0x600000, 0x10);
  gdt_init(tss_base(), tss_limit());

  // The bootloader may have selected VBE before entering protected mode.
  if (vbe_init() == 0) {
    terminal_use_vbe();
    terminal_status_message("VBE framebuffer active.");
  } else {
    terminal_status_message("VGA text mode active.");
  }

  // initialize the kheap
  terminal_status_message("Initializing KHeap.");
  kheap_init();

  // initialize the fs
  terminal_status_message("Initializing FS.");
  fs_init();

  // initialize the disks
  terminal_status_message("Initializing Disks.");
  disk_search_and_init();

  // initialize the idt
  terminal_status_message("Initializing IDT.");
  idt_init();

  // set up paging (kheap must be initialized first)
  terminal_status_message("Initializing paging.");
  kernel_chunk = paging_new_4gb(PAGING_IS_WRITEABLE | PAGING_IS_PRESENT |
                                PAGING_ACCESS_FROM_ALL);
  if (!kernel_chunk) {
    terminal_error_message("Failed to create paging structures.");
    exception_halt();
  }
  paging_switch(paging_4gb_chunk_get_directory(kernel_chunk));
  enable_paging();
  terminal_status_message("Paging enabled.");

  // start listening for interrupts
  enable_interrupts();
  terminal_status_message("Enabled interrupts.");

  test_all();

  kernel_panic("Kernel halted.");
}
