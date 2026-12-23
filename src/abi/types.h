#ifndef NACREOS_ABI_TYPES_H
#define NACREOS_ABI_TYPES_H
#include <stdint.h>

typedef unsigned int NACREOS_DISK_TYPE;
#define NACREOS_DISK_TYPE_REAL 0

typedef unsigned int FILE_SEEK_MODE;
enum { SEEK_SET, SEEK_CUR, SEEK_END };

typedef unsigned int FILE_MODE;
enum { FILE_MODE_READ, FILE_MODE_WRITE, FILE_MODE_APPEND, FILE_MODE_INVALID };

struct disk;
struct path_part;
struct path_root {
  int drive_no;
  struct path_part *first;
};

struct path_part {
  const char *part;
  struct path_part *next;
};

typedef void *(*FS_OPEN_FUNCTION)(struct disk *disk, struct path_part *path,
                                  FILE_MODE mode);
typedef int (*FS_RESOLVE_FUNCTION)(struct disk *disk);
typedef int (*FS_READ_FUNCTION)(struct disk *disk, void *private, uint32_t size,
                                uint32_t nmemb, char *out);
typedef int (*FS_SEEK_FUNCTION)(void *private, uint32_t offset,
                                FILE_SEEK_MODE seek_mode);
typedef int (*FS_CLOSE_FUNCTION)(void *private);
typedef int (*FS_STAT_FUNCTION)(void *private, uint32_t *filesize);

struct filesystem {
  FS_RESOLVE_FUNCTION resolve;
  FS_OPEN_FUNCTION open;
  FS_READ_FUNCTION read;
  FS_SEEK_FUNCTION seek;
  FS_CLOSE_FUNCTION close;
  FS_STAT_FUNCTION stat;
  char name[20];
};

struct file_descriptor {
  int index;
  struct filesystem *filesystem;
  void *private;
  struct disk *disk;
};

struct disk {
  NACREOS_DISK_TYPE type;
  int sector_size;
  int id;
  struct filesystem *filesystem;
  void *fs_private;
};

struct disk_stream;

#endif
