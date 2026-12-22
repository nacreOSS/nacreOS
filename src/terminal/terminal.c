#include "terminal.h"
#include "string/string.h"
#include <stddef.h>
#include <stdint.h>

static uint16_t *video_mem;
static uint16_t terminal_row;
static uint16_t terminal_col;

static uint16_t terminal_make_char(char c, char color) {
  return (color << 8) | c;
}

static void terminal_scroll(void) {
  for (uint16_t y = 1; y < VGA_HEIGHT; y++) {
    for (uint16_t x = 0; x < VGA_WIDTH; x++)
      video_mem[(y - 1) * VGA_WIDTH + x] = video_mem[y * VGA_WIDTH + x];
  }
  for (uint16_t x = 0; x < VGA_WIDTH; x++)
    video_mem[(VGA_HEIGHT - 1) * VGA_WIDTH + x] = terminal_make_char(' ', 0);
  terminal_col = VGA_HEIGHT - 1;
}

static void terminal_advance_line(void) {
  terminal_row = 0;
  terminal_col++;
  if (terminal_col >= VGA_HEIGHT)
    terminal_scroll();
}

static void terminal_putchar(int x, int y, char c, char color) {
  video_mem[y * VGA_WIDTH + x] = terminal_make_char(c, color);
}

static void terminal_writechar(char c, int color) {
  if (c == '\n') {
    terminal_advance_line();
    return;
  }
  terminal_putchar(terminal_row, terminal_col, c, color);
  terminal_row++;
  if (terminal_row >= VGA_WIDTH) {
    terminal_advance_line();
  }
}

void terminal_print(const char *str, char color) {
  size_t len = strlen(str);
  for (size_t i = 0; i < len; i++)
    terminal_writechar(str[i], color);
}

void terminal_println(const char *str, char color) {
  terminal_print(str, color);
  terminal_advance_line();
}

void terminal_initialize(void) {
  video_mem = (uint16_t *)0xB8000;
  for (int x = 0; x < VGA_WIDTH; x++)
    for (int y = 0; y < VGA_HEIGHT; y++)
      video_mem[y * VGA_WIDTH + x] = terminal_make_char(' ', 0);
  terminal_row = 0;
  terminal_col = 0;
}

void terminal_status_message(const char *str) {
  terminal_print("nacreOS: ", 11);
  terminal_println(str, 15);
}

void terminal_error_message(const char *str) {
  terminal_print("nacreOS: ", 4);
  terminal_println(str, 15);
}

void terminal_test_result(const char *name, int passed) {
  terminal_print("[", 15);
  terminal_print(passed ? "PASS" : "FAIL", passed ? 10 : 4);
  terminal_print("] ", 15);
  terminal_println(name, 15);
}
