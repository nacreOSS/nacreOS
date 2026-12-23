#include "internal.h"
#include "status.h"
#include "string/string.h"

int test_string_impl(void) {
  int before = test_failure_count();
  char left[] = "nacre";
  char right[] = "nacreOS";
  test_check("string: strlen", strlen(left) == 5);
  test_check("string: strnlen",
             strnlen(right, 4) == 4 && strnlen(right, 20) == 7);
  test_check("string: strcmp",
             strcmp(left, "nacre") == 0 && strcmp(left, right) < 0);
  test_check("string: strncmp",
             strncmp(left, right, 5) == 0 && strncmp(left, right, 6) < 0);
  char copied[8] = "xxxxxxx";
  char *copy_result = strcpy(copied, "nacre");
  test_check("string: strcpy content and terminator",
             strcmp(copied, "nacre") == 0 && copied[5] == '\0');
  test_check("string: strcpy returns destination", copy_result == copied);
  strcpy(copied, "");
  test_check("string: strcpy empty string", copied[0] == '\0');
  char bounded[8] = "xxxxxxx";
  char *bounded_result = strncpy(bounded, "nacreOS", 5);
  test_check("string: strncpy truncates and terminates",
             strncmp(bounded, "nacr", 4) == 0 && bounded[4] == '\0');
  test_check("string: strncpy returns destination",
             bounded_result == bounded);
  bounded[0] = 'x';
  strncpy(bounded, "ab", 1);
  test_check("string: strncpy count one terminates", bounded[0] == '\0');
  test_check("string: isdigit", isdigit('7') && !isdigit('x'));
  test_check("string: todigit", todigit('4') == 4 && todigit('x') == -EINVARG);
  return test_failure_count() != before;
}
