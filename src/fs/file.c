#include "file.h"
#include "config.h"
#include "fat/fat16.h"
#include "memory/heap/kheap.h"
#include "memory/memory.h"
#include "status.h"
#include "terminal/terminal.h"
#include "disk/disk.h"
#include "string/string.h"

struct filesystem *filesystems[NACREOS_MAX_FILESYSTEMS];
struct file_descriptor *file_descriptor[NACREOS_MAX_FILE_DESCRIPTORS];

static struct filesystem **fs_get_free_filesystem() {
  int i = 0;
  for (i = 0; i < NACREOS_MAX_FILESYSTEMS; i++) {
    if (filesystems[i] == 0) {
      return &filesystems[i];
    }
  }
  return 0;
}

void fs_insert_filesystem(struct filesystem *filesystem) {
  struct filesystem **fs;
  fs = fs_get_free_filesystem();
  if (!fs) {
    terminal_error_message("Problem inserting filesystem");

    while (1) {
    }
  }

  *fs = filesystem;
}

static void fs_static_load() { fs_insert_filesystem(fat16_init()); }

void fs_load() {
  memset(filesystems, 0, sizeof(filesystems));
  fs_static_load();
}

void fs_init() {
  memset(file_descriptor, 0, sizeof(file_descriptor));
  fs_load();
}

static int file_new_descriptor(struct file_descriptor **desc_out) {
  int res = -ENOMEM;
  for (int i = 0; i < NACREOS_MAX_FILE_DESCRIPTORS; i++) {
    if (file_descriptor[i] == 0) {
      struct file_descriptor *desc = kzalloc(sizeof(struct file_descriptor));
      // Descriptors start 1
      desc->index = i + 1;
      file_descriptor[i] = desc;
      *desc_out = desc;
      res = 0;
      break;
    }
  }
  return res;
}

static struct file_descriptor *file_get_descriptor(int fd) {
  if (fd <= 0 || fd >= NACREOS_MAX_FILE_DESCRIPTORS) {
    return 0;
  }
  // Decriptors start at 1
  int index = fd - 1;
  return file_descriptor[index];
}

struct filesystem *fs_resolve(struct disk *disk) {
  struct filesystem *fs = 0;
  for (int i = 0; i < NACREOS_MAX_FILESYSTEMS; i++) {
    if (filesystems[i] != 0 && filesystems[i]->resolve(disk) == 0) {
      fs = filesystems[i];
      break;
    }
  }

  return fs;
}

int fopen(const char *filename, const char *mode) {
  if (!filename || !mode || strcmp(mode, "r") != 0)
    return -EINVARG;
  struct path_root *root = pp_parse(filename, 0);
  if (!root)
    return -EBADPATH;
  struct disk *disk = disk_get(root->drive_no);
  if (!disk || !disk->filesystem || !disk->filesystem->open) {
    pp_free(root);
    return -EIO;
  }
  struct file_descriptor *desc = 0;
  int res = file_new_descriptor(&desc);
  if (res < 0) {
    pp_free(root);
    return res;
  }
  desc->filesystem = disk->filesystem;
  desc->disk = disk;
  desc->private = disk->filesystem->open(disk, root->first, FILE_MODE_READ);
  pp_free(root);
  if ((intptr_t)desc->private < 0) {
    int error = (int)(intptr_t)desc->private;
    file_descriptor[desc->index - 1] = 0;
    kfree(desc);
    return error;
  }
  return desc->index;
}

int fread(void *ptr, uint32_t size, uint32_t nmemb, int fd) {
  struct file_descriptor *desc = file_get_descriptor(fd);
  if (!desc || !ptr || !desc->filesystem->read)
    return -EINVARG;
  return desc->filesystem->read(desc->disk, desc->private, size, nmemb, ptr);
}

int fseek(int fd, uint32_t offset, FILE_SEEK_MODE mode) {
  struct file_descriptor *desc = file_get_descriptor(fd);
  if (!desc || !desc->filesystem->seek)
    return -EINVARG;
  return desc->filesystem->seek(desc->private, offset, mode);
}

int fclose(int fd) {
  struct file_descriptor *desc = file_get_descriptor(fd);
  if (!desc)
    return -EINVARG;
  int res = desc->filesystem->close ? desc->filesystem->close(desc->private) : 0;
  file_descriptor[fd - 1] = 0;
  kfree(desc);
  return res;
}
