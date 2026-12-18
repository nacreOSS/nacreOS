#ifndef DISK_H
#define DISK_H

#define NACREOS_DISK_TYPE_REAL 0

#include "fs/file.h"

typedef unsigned int NACREOS_DISK_TYPE;

struct disk {
  NACREOS_DISK_TYPE type;
  int sector_size;

  struct filesystem* filesystem;
};

struct disk *disk_get(int index);

int disk_read_block(struct disk *idisk, unsigned int lba, int total, void *buf);
void disk_search_and_init();

#endif
