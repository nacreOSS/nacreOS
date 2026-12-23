#ifndef TSS_H
#define TSS_H

#include <stdint.h>

uint32_t tss_base(void);
uint32_t tss_limit(void);
void tss_init(uint32_t kernel_stack_top, uint32_t kernel_data_selector);
void tss_load(int tss_segment);
#endif
