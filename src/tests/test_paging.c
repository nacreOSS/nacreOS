#include "internal.h"
#include "memory/paging/paging.h"
#include "status.h"

int test_paging_impl(void) {
  int before = test_failure_count();
  uint32_t directory[PAGING_TOTAL_ENTRIES_PER_TABLE] = {0};
  uint32_t table[PAGING_TOTAL_ENTRIES_PER_TABLE]
      __attribute__((aligned(4096))) = {0};
  directory[0] = (uint32_t)table | PAGING_IS_PRESENT;
  struct paging_4gb_chunk chunk = {directory};
  test_check("paging: address alignment",
             paging_is_aligned((void *)0x1000) &&
                 !paging_is_aligned((void *)0x1001));
  test_check("paging: get directory",
             paging_4gb_chunk_get_directory(&chunk) == directory);
  test_check("paging: paging_set",
             paging_set(directory, (void *)0x1000, 0x12345678) == 0 &&
                 table[1] == 0x12345678);
  test_check("paging: reject unaligned mapping",
             paging_set(directory, (void *)0x1001, 0) == -EINVARG);
  return test_failure_count() != before;
}
