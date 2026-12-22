#include "config.h"
#include "disk/disk.h"
#include "fs/file.h"
#include "internal.h"
#include "status.h"
#include "string/string.h"
#include <stdint.h>

int test_disk_impl(void) {
  int before = test_failure_count();

  fs_init();
  disk_search_and_init();

  struct disk *disk = disk_get(0);

  test_check("disk: disk_get",
             disk && disk->sector_size == NACREOS_SECTOR_SIZE);
  test_check("disk: FAT16 filesystem resolved",
             disk && disk->filesystem && disk->fs_private &&
                 strcmp(disk->filesystem->name, "FAT16") == 0);
  test_check("disk: invalid index", disk_get(-1) == 0 && disk_get(1) == 0);
  test_check("disk: reject invalid device",
             disk_read_block(0, 0, 0, 0) == -EIO);
  uint8_t sector[NACREOS_SECTOR_SIZE];
  int read_ok = disk && disk_read_block(disk, 0, 1, sector) == 0;
  test_check("disk: read boot signature",
             read_ok && sector[510] == 0x55 && sector[511] == 0xaa);
  return test_failure_count() != before;
}
