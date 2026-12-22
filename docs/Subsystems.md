# Subsystems

This page records what the current code implements and the main limits to keep in mind.

## Kernel and console

`src/kernel.c` initializes VGA text output, the heap, filesystem, disk abstraction, IDT, and paging, then enables interrupts and runs the module test suites. The terminal writes to VGA text memory at `0xb8000`. It supports strings and newlines; it does not yet scroll when output reaches the bottom of the screen. Some kernel status messages currently spell “Initializing” as “Initilaizing.”

## Rust string helpers

`src/string/string.rs` is a `no_std` Rust module exporting C ABI `strlen`, `strnlen`, `strcmp`, `strncmp`, `isdigit`, and `todigit`. The terminal calls Rust's `strlen`; C callers use the declarations in `src/string/string.h`. These helpers operate on bytes, do not allocate, and do not assume UTF-8. The Rust module uses edition 2024.

The values in `src/config.h` and `src/status.h` remain compile-time macros for C. `src/config.c` exports `NACREOS_SECTOR_SIZE_RS` from the sector-size macro, and `src/status.c` exports `_RS` status-code symbols for Rust to use without duplicating those values.

## Path parsing

`src/fs/pathparser.c` parses paths in the form `0:/directory/file` into a drive number and a linked list of path components. It bounds input paths using `NACREOS_MAX_PATH`, validates the drive prefix, and provides `pp_free()` to release a parsed path. Relative paths and current-directory resolution are not implemented yet.

## Tests

The module suites live in `src/tests/test_<module>.c`; their public wrappers are declared in `src/tests/test.h`. A wrapper such as `test_string()` runs that suite, prints its pass/fail summary and failure names to VGA, and returns `0` for pass or `1` for fail. `test_all()` runs every suite and prints aggregate totals. Kernel startup currently invokes `test_all()` after initialization. The disk and stream suites read the boot sector and verify its `0x55, 0xaa` signature at byte offsets 510–511, then release stream allocations. Other tests use local paging structures and free heap allocations; they do not switch the active page directory or alter interrupt state.

## Heap

`src/memory/heap/` implements a fixed-size, block-based kernel heap with `kmalloc`, `kzalloc`, and `kfree` wrappers. Allocation and free paths validate block runs and reject invalid frees. The heap uses a fixed physical address and is not backed by a physical frame allocator.

## Paging

`src/memory/paging/` builds page tables for a 4 GiB identity map using 4 KiB pages, loads the directory into CR3, and enables paging in CR0. Allocation failures are reported and partially built tables are freed. The map does not use a firmware memory map, and there is not yet a page-fault reporter or a complete map/unmap/translate interface.

## Interrupts

`src/idt/` installs the IDT and assembly stubs. The 8259 PICs are remapped to vectors `0x20`–`0x2f`; IRQ0 (timer), IRQ1 (keyboard), and IRQ2 (cascade) are unmasked on the master PIC, while all slave-PIC IRQs are masked. The generic IRQ handler only acknowledges the interrupt; the keyboard handler prints a diagnostic and acknowledges IRQ1. No PIT programming or timer tick is implemented, so unmasking IRQ0 does not provide a functioning timer. CPU exceptions currently halt safely rather than reporting saved state.

## Filesystem and disk

`src/fs/file.c` provides a small file API and selects the FAT16 driver for disks whose boot sector matches the FAT16 format. `src/fs/fat/fat16.rs` implements FAT16 volume parsing, path resolution, and read-only open/read/seek/close operations. File modes for writing are not supported. The build image contains `testfiles/hello.txt` in its root directory, and file tests exercise reads through the API. The driver has limited validation and should not be treated as robust against malformed volumes.

`src/disk/` exposes basic ATA PIO reads from the primary master drive through a disk interface. The Rust stream layer reads arbitrary byte ranges by splitting requests at sector boundaries. The boot sector's initial ATA read count is calculated from the kernel image size at build time. Both ATA paths poll the controller without a timeout or full error handling.
