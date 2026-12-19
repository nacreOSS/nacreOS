#ifndef FILE_H
#define FILE_H

#include "pathparser.h"

void fs_init();
int fopen(const char *filename, const char mode);
void fs_insert_filesystem(struct filesystem *filesystem);
struct filesystem *fs_resolve(struct disk *disk);

#endif
