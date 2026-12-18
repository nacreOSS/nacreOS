#include "pathparser.h"
#include "config.h"
#include "kernel.h"
#include "memory/heap/kheap.h"
#include "memory/memory.h"
#include "status.h"
#include "string/string.h"

static int pp_validate_path(const char *filename, size_t len) {
  return filename && len >= 3 && len <= NACREOS_MAX_PATH &&
         isdigit(filename[0]) && memcmp(&filename[1], ":/", 2) == 0;
}

static int pp_get_drive_by_path(const char **path, size_t len) {
  if (!pp_validate_path(*path, len))
    return -EBADPATH;

  int drive_no = todigit(*path[0]);

  *path += 3;
  return drive_no;
}

static struct path_root *pp_create_root(int drive_number) {
  struct path_root *path_r = kzalloc(sizeof(struct path_root));
  if (!path_r)
    return 0;
  path_r->drive_no = drive_number;
  path_r->first = 0;
  return path_r;
}

static const char *pp_get_path_part(const char **path) {
  char *result_path_part = kzalloc(NACREOS_MAX_PATH);
  if (!result_path_part)
    return 0;
  int i = 0;
  while (**path != '/' && **path != 0x00) {
    if (i >= NACREOS_MAX_PATH - 1) {
      kfree(result_path_part);
      return 0;
    }
    result_path_part[i] = **path;
    *path += 1;
    i++;
  }

  if (**path == '/') {
    *path += 1;
  }

  if (i == 0) {
    kfree(result_path_part);
    result_path_part = 0;
  }

  return result_path_part;
}

struct path_part *pp_parse_path_part(struct path_part *last_part,
                                     const char **path) {
  const char *path_part_str = pp_get_path_part(path);
  if (!path_part_str) {
    return 0;
  }

  struct path_part *part = kzalloc(sizeof(struct path_part));
  if (!part) {
    kfree((void *)path_part_str);
    return 0;
  }
  part->part = path_part_str;
  part->next = 0x00;

  if (last_part) {
    last_part->next = part;
  }

  return part;
}

void pp_free(struct path_root *root) {
  if (!root)
    return;
  struct path_part *part = root->first;
  while (part) {
    struct path_part *next_part = part->next;
    kfree((void *)part->part);
    kfree(part);
    part = next_part;
  }

  kfree(root);
}

struct path_root *pp_parse(const char *path,
                           const char *current_directory_path) {
  int res = 0;
  if (!path)
    return 0;
  size_t path_len = strnlen(path, NACREOS_MAX_PATH + 1);
  if (path_len > NACREOS_MAX_PATH)
    return 0;

  const char *tmp_path = path;
  struct path_root *path_root = 0;

  res = pp_get_drive_by_path(&tmp_path, path_len);
  if (res < 0)
    return 0;

  path_root = pp_create_root(res);
  if (!path_root)
    return 0;

  struct path_part *first_part = pp_parse_path_part(NULL, &tmp_path);
  path_root->first = first_part;
  if (!first_part && *tmp_path != 0) {
    pp_free(path_root);
    return 0;
  }

  struct path_part *part = first_part;
  while (part && *tmp_path != 0) {
    struct path_part *next = pp_parse_path_part(part, &tmp_path);
    if (!next && *tmp_path != 0) {
      pp_free(path_root);
      return 0;
    }
    part = next;
  }

  return path_root;
}
