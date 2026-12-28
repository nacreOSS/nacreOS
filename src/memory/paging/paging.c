#include "paging.h"
#include "memory/heap/kheap.h"
#include "status.h"

static uint32_t *current_directory = 0;
extern void paging_load_directory(uint32_t *directory);

struct paging_4gb_chunk *paging_new_4gb(uint8_t flags) {
  uint32_t *directory =
      kzalloc(sizeof(uint32_t) * PAGING_TOTAL_ENTRIES_PER_TABLE);
  if (!directory)
    return 0;

  uint32_t offset = 0;

  for (int i = 0; i < PAGING_TOTAL_ENTRIES_PER_TABLE; i++) {
    uint32_t *entry =
        kzalloc(sizeof(uint32_t) * PAGING_TOTAL_ENTRIES_PER_TABLE);
    if (!entry) {
      for (int j = 0; j < i; j++)
        kfree((void *)(directory[j] & 0xfffff000));
      kfree(directory);
      return 0;
    }
    for (int b = 0; b < PAGING_TOTAL_ENTRIES_PER_TABLE; b++)
      entry[b] = (offset + (b * PAGING_PAGE_SIZE)) | flags;
    offset += PAGING_TOTAL_ENTRIES_PER_TABLE * PAGING_PAGE_SIZE;
    directory[i] = (uint32_t)entry | flags | PAGING_IS_WRITEABLE;
  }

  struct paging_4gb_chunk *chunk = kzalloc(sizeof(struct paging_4gb_chunk));
  if (!chunk) {
    for (int i = 0; i < PAGING_TOTAL_ENTRIES_PER_TABLE; i++)
      kfree((void *)(directory[i] & 0xfffff000));
    kfree(directory);
    return 0;
  }
  chunk->directory_entry = directory;
  return chunk;
}

void paging_switch(uint32_t *directory) {
  paging_load_directory(directory);
  current_directory = directory;
}

void paging_free_4gb(struct paging_4gb_chunk *chunk) {
  if (!chunk)
    return;

  uint32_t *directory = chunk->directory_entry;
  if (!directory)
    return;

  for (int i = 0; i < PAGING_TOTAL_ENTRIES_PER_TABLE; i++) {
    uint32_t *table = (uint32_t *)(directory[i] & 0xfffff000);
    if (table)
      kfree(table);
  }

  kfree(directory);
  kfree(chunk);
}

uint32_t *paging_4gb_chunk_get_directory(struct paging_4gb_chunk *chunk) {
  return chunk->directory_entry;
}

bool paging_is_aligned(void *addr) {
  return ((uint32_t)addr % PAGING_PAGE_SIZE) == 0;
}

static int paging_get_indexes(void *virt, uint32_t *dir_index,
                              uint32_t *table_index) {
  int res = 0;
  if (!paging_is_aligned(virt)) {
    res = -EINVARG;
    goto out;
  }

  *dir_index =
      ((uint32_t)virt / (PAGING_TOTAL_ENTRIES_PER_TABLE * PAGING_PAGE_SIZE));
  *table_index =
      ((uint32_t)virt % (PAGING_TOTAL_ENTRIES_PER_TABLE * PAGING_PAGE_SIZE)) /
      PAGING_PAGE_SIZE;

out:
  return res;
}

int paging_set(uint32_t *directory, void *virt, uint32_t val) {
  uint32_t dir_index = 0, table_index = 0;
  int res = 0;

  if (!directory || !paging_is_aligned(virt)) {
    res = -EINVARG;
    goto out;
  }

  if (paging_get_indexes(virt, &dir_index, &table_index) < 0)
    goto out;

  uint32_t entry = directory[dir_index];
  uint32_t *table = (uint32_t *)(entry & 0xfffff000);
  table[table_index] = val;

  // Ring 3 needs the user bit in the directory entry as well as the table entry
  if (val & PAGING_ACCESS_FROM_ALL)
    directory[dir_index] |= PAGING_ACCESS_FROM_ALL;

out:
  return res;
}

void *paging_align_address(void *ptr) {
  uint32_t address = (uint32_t)ptr;
  uint32_t remainder = address % PAGING_PAGE_SIZE;
  if (!remainder)
    return ptr;
  uint32_t increment = PAGING_PAGE_SIZE - remainder;
  if (address > UINT32_MAX - increment)
    return 0;
  return (void *)(address + increment);
}

int paging_map(uint32_t *directory, void *virt, void *phys, int flags) {
  if (!directory || !paging_is_aligned(virt) || !paging_is_aligned(phys))
    return -EINVARG;
  return paging_set(directory, virt, (uint32_t)phys | (uint32_t)flags);
}

int paging_map_range(uint32_t *directory, void *virt, void *phys, int count,
                     int flags) {
  if (!directory || count < 0 || !paging_is_aligned(virt) ||
      !paging_is_aligned(phys))
    return -EINVARG;

  uint32_t virt_address = (uint32_t)virt;
  uint32_t phys_address = (uint32_t)phys;
  uint32_t range_pages = (uint32_t)count;
  if (range_pages > UINT32_MAX / PAGING_PAGE_SIZE)
    return -EINVARG;
  uint32_t bytes = range_pages * PAGING_PAGE_SIZE;
  if (virt_address > UINT32_MAX - bytes ||
      phys_address > UINT32_MAX - bytes)
    return -EINVARG;

  for (int i = 0; i < count; i++) {
    int res = paging_map(directory, virt, phys, flags);
    if (res < 0)
      return res;
    virt = (void *)((uint32_t)virt + PAGING_PAGE_SIZE);
    phys = (void *)((uint32_t)phys + PAGING_PAGE_SIZE);
  }
  return OK;
}

int paging_map_to(uint32_t *directory, void *virt, void *phys, void *phys_end,
                  int flags) {
  uint32_t virt_address = (uint32_t)virt;
  uint32_t phys_address = (uint32_t)phys;
  uint32_t end_address = (uint32_t)phys_end;
  if (!directory || virt_address % PAGING_PAGE_SIZE ||
      phys_address % PAGING_PAGE_SIZE || end_address % PAGING_PAGE_SIZE ||
      end_address < phys_address)
    return -EINVARG;

  uint32_t bytes = end_address - phys_address;
  if (bytes % PAGING_PAGE_SIZE || bytes / PAGING_PAGE_SIZE > 0x7fffffffU)
    return -EINVARG;
  if (virt_address > UINT32_MAX - bytes)
    return -EINVARG;
  return paging_map_range(directory, virt, phys,
                          (int)(bytes / PAGING_PAGE_SIZE), flags);
}