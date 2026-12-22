#ifndef FILE_H
#define FILE_H

#include "pathparser.h"
#include <stdint.h>

struct filesystem *fs_resolve(struct disk *disk);

void fs_init();
int fopen(const char *filename, const char *mode);
int fread(void *ptr, uint32_t size, uint32_t nmemb, int fd);
int fseek(int fd, uint32_t offset, FILE_SEEK_MODE mode);
int fclose(int fd);
void fs_insert_filesystem(struct filesystem *filesystem);

#endif
