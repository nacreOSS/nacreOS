#ifndef NACREOS_TEST_INTERNAL_H
#define NACREOS_TEST_INTERNAL_H

void test_check(const char *name, int passed);
int test_failure_count(void);

int test_string_impl(void);
int test_memory_impl(void);
int test_pathparser_impl(void);
int test_heap_impl(void);
int test_kheap_impl(void);
int test_disk_impl(void);
int test_file_impl(void);
int test_streamer_impl(void);
int test_paging_impl(void);
int test_status_impl(void);
int test_terminal_impl(void);
int test_process_impl(void);

#endif
