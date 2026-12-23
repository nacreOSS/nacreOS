#include "idt.h"
#include "config.h"
#include "io/io.h"
#include "memory/memory.h"
#include "terminal/console.h"
#include <stdint.h>

extern void idt_load(struct idtr_desc *ptr);
extern void int21h();
extern void no_interrupt();
extern void irq_master();
extern void irq_slave();
extern void exception_halt();

void int21h_handler() {
  terminal_println("Keyboard pressed!", TERMINAL_COLOR_WHITE);
  outb(0x20, 0x20);
}

void irq_master_handler() { outb(0x20, 0x20); }
void irq_slave_handler() {
  outb(0xA0, 0x20);
  outb(0x20, 0x20);
}
struct idt_desc idt_descriptors[NACREOS_TOTAL_INTERRUPTS];
struct idtr_desc idtr_descriptor;

void idt_set(int interrupt_no, void *address) {
  struct idt_desc *desc = &idt_descriptors[interrupt_no];
  desc->offset_1 = (uint32_t)address & 0x0000ffff;
  desc->selector = KERNEL_CODE_SELECTOR;
  desc->zero = 0x00;
  desc->type_attr = 0x8e; // Present, ring 0, 32-bit interrupt gate.
  desc->offset_2 = (uint32_t)address >> 16;
}

void idt_init() {
  memset(idt_descriptors, 0, sizeof(idt_descriptors));
  idtr_descriptor.limit = sizeof(idt_descriptors) - 1;
  idtr_descriptor.base = (uint32_t)idt_descriptors;

  for (int i = 0; i < NACREOS_TOTAL_INTERRUPTS; i++)
    idt_set(i, no_interrupt);

  // Exceptions can push error codes; stop safely instead of returning with
  // an assumed stack layout.
  for (int i = 0; i < 32; i++)
    idt_set(i, exception_halt);

  // The PICs are remapped to vectors 0x20-0x2f.
  for (int i = 0x20; i <= 0x27; i++)
    idt_set(i, irq_master);
  for (int i = 0x28; i <= 0x2f; i++)
    idt_set(i, irq_slave);

  idt_set(0x21, int21h);

  // call to asm to load idt
  idt_load(&idtr_descriptor);
}
