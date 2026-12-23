#ifndef NACREOS_STRING_H
#define NACREOS_STRING_H

#include <stdbool.h>
#include <stddef.h>

size_t strlen(const char *str);
size_t strnlen(const char *str, size_t max);
int strcmp(const char *left, const char *right);
int strncmp(const char *left, const char *right, size_t count);
char *strcpy(char *dest, const char *src);
char *strncpy(char *dest, const char *src, size_t count);

bool isdigit(char ch);
int todigit(char ch);

#endif
