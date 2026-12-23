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
  test_check("paging: reject null mapping", paging_set(0, (void *)0x1000, 0) ==
                                                 -EINVARG);
  test_check("paging: align address",
             paging_align_address((void *)0x1000) == (void *)0x1000 &&
                 paging_align_address((void *)0x1001) == (void *)0x2000 &&
                 paging_align_address((void *)0) == (void *)0);
  test_check("paging: map and map_range",
             paging_map(directory, (void *)0x2000, (void *)0x4000,
                        PAGING_IS_PRESENT | PAGING_IS_WRITEABLE) == 0 &&
                 table[2] ==
                     (0x4000u | PAGING_IS_PRESENT | PAGING_IS_WRITEABLE) &&
                 paging_map_range(directory, (void *)0x3000, (void *)0x5000,
                                  2, PAGING_IS_PRESENT) == 0 &&
                 table[3] == (0x5000u | PAGING_IS_PRESENT) &&
                 table[4] == (0x6000u | PAGING_IS_PRESENT));
  test_check("paging: reject invalid ranges",
             paging_map_range(directory, (void *)0x3001, (void *)0x5000, 1,
                              PAGING_IS_PRESENT) == -EINVARG &&
                 paging_map_range(directory, (void *)0x3000, (void *)0x5000,
                                  -1, PAGING_IS_PRESENT) == -EINVARG &&
                 paging_map_to(directory, (void *)0x3000, (void *)0x5000,
                               (void *)0x4fff, PAGING_IS_PRESENT) == -EINVARG &&
                 paging_map_to(directory, (void *)0x3000, (void *)0x5000,
                               (void *)0x3000, PAGING_IS_PRESENT) == -EINVARG);
  return test_failure_count() != before;
}
