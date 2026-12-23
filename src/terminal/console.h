#ifndef NACREOS_CONSOLE_H
#define NACREOS_CONSOLE_H

#define VGA_WIDTH 80
#define VGA_HEIGHT 20

void terminal_initialize(void);
void terminal_use_vbe(void);
void terminal_print(const char *str, char color);
void terminal_println(const char *str, char color);
void terminal_status_message(const char *str);
void terminal_error_message(const char *str);
void terminal_test_result(const char *name, int passed);

#endif
