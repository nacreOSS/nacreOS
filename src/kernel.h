#ifndef KERNEL_H
#define KERNEL_H

#include <stddef.h>
#include <stdint.h>

void kernel_main();
void kernel_panic(const char *message);
void gdt_init(uint32_t tss_base, uint32_t tss_limit);
#endif
