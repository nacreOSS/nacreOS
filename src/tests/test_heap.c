#include "config.h"
#include "internal.h"
#include "memory/heap/heap.h"
#include "status.h"

int test_heap_impl(void) {
  int before = test_failure_count();
  static unsigned char arena[NACREOS_HEAP_BLOCK_SIZE * 4]
      __attribute__((aligned(NACREOS_HEAP_BLOCK_SIZE)));
  static HEAP_BLOCK_TABLE_ENTRY entries[4];
  struct heap_table table = {entries, 4};
  struct heap heap;
  int created = heap_create(&heap, arena, arena + sizeof(arena), &table) == 0;
  void *first = created ? heap_malloc(&heap, 1) : 0;
  void *second = created ? heap_malloc(&heap, NACREOS_HEAP_BLOCK_SIZE + 1) : 0;
  test_check("heap: heap_create", created);
  test_check("heap: heap_malloc",
             first == arena && second == arena + NACREOS_HEAP_BLOCK_SIZE);
  heap_free(&heap, first);
  void *reused = heap_malloc(&heap, 1);
  test_check("heap: heap_free", reused == arena);
  heap_free(&heap, reused);
  test_check("heap: reject invalid heap",
             heap_create(&heap, arena + 1, arena + sizeof(arena), &table) ==
                 -EINVARG);
  return test_failure_count() != before;
}
