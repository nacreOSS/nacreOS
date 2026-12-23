#include "fs/pathparser.h"
#include "internal.h"
#include "string/string.h"

int test_pathparser_impl(void) {
  int before = test_failure_count();
  struct path_root *root = pp_parse("0:/home/user/file", 0);
  int passed = root && root->drive_no == 0 && root->first &&
               strcmp(root->first->part, "home") == 0 && root->first->next &&
               strcmp(root->first->next->part, "user") == 0 &&
               root->first->next->next &&
               strcmp(root->first->next->next->part, "file") == 0 &&
               !root->first->next->next->next;
  test_check("pathparser: pp_parse", passed);
  pp_free(root);

  root = pp_parse("0:/", 0);
  passed = root && root->drive_no == 0 && !root->first;
  test_check("pathparser: root path", passed);
  pp_free(root);
  test_check("pathparser: reject invalid paths",
             pp_parse("x:/bad", 0) == 0 && pp_parse("0:bad", 0) == 0 &&
                 pp_parse(0, 0) == 0);
  return test_failure_count() != before;
}
