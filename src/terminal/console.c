#include "console.h"
#include "framebuffer_terminal.h"
#include "string/string.h"
#include <stddef.h>
#include <stdint.h>

static uint16_t *video_mem;
static uint16_t terminal_row;
static uint16_t terminal_col;
static int terminal_vbe_enabled;

static uint32_t terminal_rgb_color(terminal_color_t color) {
  static const uint32_t colors[16] = {
      VBE_COLOR_BLACK,         VBE_COLOR_BLUE,        VBE_COLOR_GREEN,
      VBE_COLOR_CYAN,          VBE_COLOR_RED,         VBE_COLOR_MAGENTA,
      VBE_COLOR_BROWN,         VBE_COLOR_LIGHT_GRAY,  VBE_COLOR_DARK_GRAY,
      VBE_COLOR_LIGHT_BLUE,    VBE_COLOR_LIGHT_GREEN, VBE_COLOR_LIGHT_CYAN,
      VBE_COLOR_LIGHT_RED,     VBE_COLOR_LIGHT_MAGENTA, VBE_COLOR_YELLOW,
      VBE_COLOR_WHITE};
  return colors[(uint8_t)color & 0x0f];
}

static uint16_t terminal_make_char(char c, terminal_color_t color) {
  return ((uint16_t)color << 8) | (uint8_t)c;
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

static void terminal_putchar(int x, int y, char c, terminal_color_t color) {
  video_mem[y * VGA_WIDTH + x] = terminal_make_char(c, color);
}

static void terminal_writechar(char c, terminal_color_t color) {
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

void terminal_print(const char *str, terminal_color_t color) {
  if (terminal_vbe_enabled) {
    vbe_print(str, (vbe_color_t)terminal_rgb_color(color));
    return;
  }
  size_t len = strlen(str);
  for (size_t i = 0; i < len; i++)
    terminal_writechar(str[i], color);
}

void terminal_println(const char *str, terminal_color_t color) {
  if (terminal_vbe_enabled) {
    vbe_println(str, (vbe_color_t)terminal_rgb_color(color));
    return;
  }
  terminal_print(str, color);
  terminal_advance_line();
}

void terminal_initialize(void) {
  terminal_vbe_enabled = 0;
  video_mem = (uint16_t *)0xB8000;
  for (int x = 0; x < VGA_WIDTH; x++)
    for (int y = 0; y < VGA_HEIGHT; y++)
      video_mem[y * VGA_WIDTH + x] = terminal_make_char(' ', 0);
  terminal_row = 0;
  terminal_col = 0;
}

void terminal_use_vbe(void) { terminal_vbe_enabled = 1; }

void terminal_status_message(const char *str) {
  terminal_print("nacreOS: ", TERMINAL_COLOR_LIGHT_CYAN);
  terminal_println(str, TERMINAL_COLOR_WHITE);
}

void terminal_error_message(const char *str) {
  terminal_print("nacreOS: ", TERMINAL_COLOR_RED);
  terminal_println(str, TERMINAL_COLOR_WHITE);
}

void terminal_test_result(const char *name, int passed) {
  terminal_print("[", TERMINAL_COLOR_WHITE);
  terminal_print(passed ? "PASS" : "FAIL",
                 passed ? TERMINAL_COLOR_LIGHT_GREEN : TERMINAL_COLOR_RED);
  terminal_print("] ", TERMINAL_COLOR_WHITE);
  terminal_println(name, TERMINAL_COLOR_WHITE);
}
