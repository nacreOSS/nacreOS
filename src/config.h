#ifndef CONFIG_H
#define CONFIG_H

#define NACREOS_TOTAL_INTERRUPTS 512
#define KERNEL_DATA_SELECTOR 0x10
#define KERNEL_CODE_SELECTOR 0x08

/// Heap Stuff ///
// 100MB heap size
#define NACREOS_HEAP_SIZE_BYTES 104857600
// 4KB block size
#define NACREOS_HEAP_BLOCK_SIZE 4096
#define NACREOS_HEAP_ADDRESS 0x01000000
#define NACREOS_HEAP_TABLE_ADDRESS 0x00007e00

/// Disk Stuff ///
#define NACREOS_SECTOR_SIZE 512
#define NACREOS_MAX_PATH 256

/// File Stuff ///
#define NACREOS_MAX_FILESYSTEMS 5
#define NACREOS_MAX_FILE_DESCRIPTORS 512  


/// Constant exporting for rust ///
#include <stdint.h>
extern const uint32_t NACREOS_SECTOR_SIZE_RS;

#endif
