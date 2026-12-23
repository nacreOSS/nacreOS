#ifndef NACREOS_FRAMEBUFFER_TERMINAL_H
#define NACREOS_FRAMEBUFFER_TERMINAL_H

#include <stdint.h>

typedef enum {
  VBE_COLOR_BLACK = 0x000000,
  VBE_COLOR_BLUE = 0x0000AA,
  VBE_COLOR_GREEN = 0x00AA00,
  VBE_COLOR_CYAN = 0x00AAAA,
  VBE_COLOR_RED = 0xAA0000,
  VBE_COLOR_MAGENTA = 0xAA00AA,
  VBE_COLOR_BROWN = 0xAA5500,
  VBE_COLOR_LIGHT_GRAY = 0xAAAAAA,
  VBE_COLOR_DARK_GRAY = 0x555555,
  VBE_COLOR_LIGHT_BLUE = 0x5555FF,
  VBE_COLOR_LIGHT_GREEN = 0x55FF55,
  VBE_COLOR_LIGHT_CYAN = 0x55FFFF,
  VBE_COLOR_LIGHT_RED = 0xFF5555,
  VBE_COLOR_LIGHT_MAGENTA = 0xFF55FF,
  VBE_COLOR_YELLOW = 0xFFFF55,
  VBE_COLOR_WHITE = 0xFFFFFF,
  VBE_COLOR_NACRE_PEARL = 0xF4F1EA,
  VBE_COLOR_NACRE_TEAL = 0x4FD1C5,
  VBE_COLOR_NACRE_CORAL = 0xFF6B6B
} vbe_color_t;

/*
 * Initialize the optional XRGB8888 framebuffer text renderer from the boot
 * information written by the BIOS bootloader at physical address 0x500. The
 * bootloader selects the VBE mode before entering protected mode. Text uses
 * the embedded Linux default8x16 VGA console font.
 */
int vbe_init(void);
void vbe_print(const char *str, vbe_color_t color);
void vbe_println(const char *str, vbe_color_t color);
void vbe_status_message(const char *str);
void vbe_error_message(const char *str);
void vbe_test_result(const char *name, int passed);

#endif
