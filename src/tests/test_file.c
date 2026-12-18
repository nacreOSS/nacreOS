#include "internal.h"
#include "disk/disk.h"
#include "fs/file.h"
#include "status.h"
#include "string/string.h"

extern struct filesystem *filesystems[];

static int resolve_no_match(struct disk *disk) {
  (void)disk;
  return -1;
}

static int resolve_match(struct disk *disk) {
  (void)disk;
  return 0;
}

int test_file_impl(void) {
  int before = test_failure_count();
  struct filesystem no_match = {.resolve = resolve_no_match};
  struct filesystem match = {.resolve = resolve_match};
  struct disk disk = {0};

  fs_init();
  struct filesystem *fat16 = fs_resolve(&disk);
  test_check("file: FAT16 registered at init",
             fat16 != 0 && strcmp(fat16->name, "FAT16") == 0 &&
                 fat16->resolve != 0 && fat16->open != 0);

  // Replace the built-in entry so the test can exercise registration order.
  filesystems[0] = &no_match;
  fs_insert_filesystem(&no_match);
  test_check("file: resolve skips nonmatching filesystem",
             fs_resolve(&disk) == 0);

  fs_insert_filesystem(&match);
  test_check("file: resolve matching filesystem", fs_resolve(&disk) == &match);

  fs_init();
  test_check("file: init registers FAT16", fs_resolve(&disk) == fat16);
  test_check("file: fopen unsupported", fopen("/test.txt", FILE_MODE_READ) == -EIO);
  return test_failure_count() != before;
}
