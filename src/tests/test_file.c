#include "disk/disk.h"
#include "fs/file.h"
#include "internal.h"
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
  struct filesystem *fat16 = filesystems[0];
  test_check("file: FAT16 registered at init",
             fat16 != 0 && strcmp(fat16->name, "FAT16") == 0 &&
                 fat16->resolve != 0 && fat16->open != 0);

  filesystems[0] = &no_match;
  fs_insert_filesystem(&no_match);
  test_check("file: resolve skips nonmatching filesystem",
             fs_resolve(&disk) == 0);

  fs_insert_filesystem(&match);
  test_check("file: resolve matching filesystem", fs_resolve(&disk) == &match);

  fs_init();
  test_check("file: init registers FAT16", filesystems[0] == fat16);
  test_check("file: reject unsupported and invalid modes",
             fopen("0:/hello.txt", "w") == -EINVARG &&
                 fopen("0:/hello.txt", "a") == -EINVARG &&
                 fopen("0:/hello.txt", "q") == -EINVARG);
  disk_search_and_init();

  int fd = fopen("0:/hello.txt", "r");
  char contents[64] = {0};
  int read_count = fd > 0 ? fread(contents, 1, sizeof(contents) - 1, fd) : -EIO;

  test_check("file: read and verify root hello.txt",
             fd > 0 && read_count > 0 &&
                 strncmp(contents, "Hello World from filesystem", 27) == 0);
  test_check("file: reject empty read requests",
             fd > 0 && fread(contents, 0, 1, fd) == -EINVARG &&
                 fread(contents, 1, 0, fd) == -EINVARG);
  struct file_stat stat = {0};
  test_check("file: stat hello.txt",
             fd > 0 && fstat(fd, &stat) == 0 && stat.filesize > 0);
  test_check("file: reject invalid stat requests",
             fstat(-1, &stat) == -EINVARG &&
                 fstat(fd > 0 ? fd : -1, 0) == -EINVARG);

  if (fd > 0)
    test_check("file: close hello.txt", fclose(fd) == 0);

  return test_failure_count() != before;
}
