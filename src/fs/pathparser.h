#ifndef PATHPARSER_H
#define PATHPARSER_H

#include "abi/types.h"

struct path_root *pp_parse(const char *path,
                           const char *current_directory_path);
void pp_free(struct path_root *root);

#endif
