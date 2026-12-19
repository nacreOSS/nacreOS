#ifndef DISK_H
#define DISK_H

#include "abi/types.h"

struct disk *disk_get(int index);

int disk_read_block(struct disk *idisk, unsigned int lba, int total, void *buf);
void disk_search_and_init();

#endif
