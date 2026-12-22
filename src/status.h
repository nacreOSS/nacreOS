#ifndef STATUS_H
#define STATUS_H

#define OK 0
#define EIO 1
#define EINVARG 2
#define ENOMEM 3
#define EBADPATH 4
#define EFSNOTUS 5
#define ERDONLY 5

/// Constant exporting for rust ///
#include <stdint.h>
extern const int32_t OK_RS;
extern const int32_t EIO_RS;
extern const int32_t EINVARG_RS;
extern const int32_t ENOMEM_RS;
extern const int32_t EBADPATH_RS;
extern const int32_t EFSNOTUS_RS;
extern const int32_t ERDONLY_RS;

#endif
