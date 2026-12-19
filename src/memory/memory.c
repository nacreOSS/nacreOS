#include "memory.h"

void *memset(void *ptr, int c, size_t size) {
  char *c_ptr = (char *)ptr;
  for (int i = 0; i < size; i++)
    c_ptr[i] = (char)c;

  return ptr;
}

void *memcpy(void *dest, const void *src, size_t size) {
  unsigned char *dest_bytes = dest;
  const unsigned char *src_bytes = src;
  for (size_t i = 0; i < size; i++)
    dest_bytes[i] = src_bytes[i];

  return dest;
}

int memcmp(const void *s1, const void *s2, int count) {
  const unsigned char *c1 = s1;
  const unsigned char *c2 = s2;

  while (count-- > 0)
    if (*c1++ != *c2++)
      return c1[-1] < c2[-1] ? -1 : 1;

  return 0;
}
