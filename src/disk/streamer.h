#ifndef STREAMER_H
#define STREAMER_H

#include "abi/types.h"

struct disk_stream *create_disk_stream(int id);
int seek_disk_stream(struct disk_stream *stream, int pos);
int read_disk_stream(struct disk_stream *stream, void *out, int total);
int close_disk_stream(struct disk_stream *stream);

#endif
