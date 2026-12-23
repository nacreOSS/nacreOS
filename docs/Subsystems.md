# Subsystems

This page records what the current code implements and the main limits to keep in mind.

## Kernel and console

`src/kernel.c` initializes the console, heap, filesystem, disk abstraction, IDT, and paging, then enables interrupts and runs the module test suites. The console starts with VGA text output at `0xb8000`; the BIOS boot sector also attempts to select VBE mode `0x144` (1024×768×32) and records framebuffer metadata at physical address `0x500`. When that metadata is valid, the kernel switches console output to the Rust framebuffer renderer. If VBE setup fails, VGA text output remains active.

The framebuffer renderer uses an embedded 8×16 VGA font, supports text, newlines, and scrolling, and draws XRGB8888 pixels using the firmware pitch. `console.h` exposes named `TERMINAL_COLOR_*` values for the classic 16-color console palette; the framebuffer mapping is defined in `framebuffer_terminal.h` and also includes nacre pearl, teal, and coral colors. The bundled font's license is in `src/terminal/DEFAULT8X16-LICENSE.md`.

## GDT, TSS, and panic handling

`src/gdt/gdt.rs` defines and loads kernel and user code/data descriptors. `src/tasks/tss.rs` initializes a 32-bit TSS with the kernel stack and data selector used for privilege transitions, but the TSS descriptor is still reserved rather than installed in the GDT, so ring transitions are not yet operational. `kernel_panic()` prints its message and halts through the exception halt path.

## Rust string helpers

`src/string/string.rs` is a `no_std` Rust module exporting C ABI `strlen`, `strnlen`, `strcmp`, `strncmp`, `strcpy`, `strncpy`, `isdigit`, and `todigit`. The terminal calls Rust's `strlen`; C callers use the declarations in `src/string/string.h`. These helpers operate on bytes, do not allocate, and do not assume UTF-8. The Rust module uses edition 2024.

The shared C and Rust types and constants are declared in `src/abi/types.h` and `src/abi/lib.rs`. Rust modules import the shared ABI definitions from the `nacreos_abi` crate built by the Makefile. Keep mirrored values in sync when changing the ABI.

## Path parsing

`src/fs/pathparser.c` parses paths in the form `0:/directory/file` into a drive number and a linked list of path components. It bounds input paths using `NACREOS_MAX_PATH`, validates the drive prefix, and provides `pp_free()` to release a parsed path. Relative paths and current-directory resolution are not implemented yet.

## Tests

The module suites live in `src/tests/test_<module>.c`; their public wrappers are declared in `src/tests/test.h`. A wrapper such as `test_string()` runs that suite, prints its pass/fail summary and failure names to VGA, and returns `0` for pass or `1` for fail. `test_all()` runs every suite and prints aggregate totals. Kernel startup currently invokes `test_all()` after initialization. The disk and stream suites read the boot sector and verify its `0x55, 0xaa` signature at byte offsets 510–511, then release stream allocations. Other tests use local paging structures and free heap allocations; they do not switch the active page directory or alter interrupt state.

## Heap

`src/memory/heap/` implements a fixed-size, block-based kernel heap with `kmalloc`, `kzalloc`, and `kfree` wrappers. Allocation and free paths validate block runs and reject invalid frees. The heap uses a fixed physical address and is not backed by a physical frame allocator.

## Paging

`src/memory/paging/` builds page tables for a 4 GiB identity map using 4 KiB pages, loads the directory into CR3, and enables paging in CR0. It also provides helpers to align addresses and map one page, a page count, or a physical range into a directory. Allocation failures are reported and partially built tables are freed. The map does not use a firmware memory map; unmap and translate helpers and a page-fault reporter are not implemented.

## Interrupts

`src/idt/` installs the IDT and assembly stubs. The 8259 PICs are remapped to vectors `0x20`–`0x2f`; IRQ0 (timer), IRQ1 (keyboard), and IRQ2 (cascade) are unmasked on the master PIC, while all slave-PIC IRQs are masked. The generic IRQ handler only acknowledges the interrupt; the keyboard handler prints a diagnostic and acknowledges IRQ1. No PIT programming or timer tick is implemented, so unmasking IRQ0 does not provide a functioning timer. CPU exceptions currently halt safely rather than reporting saved state.

## Filesystem and disk

`src/fs/file.c` provides a small file API and selects the FAT16 driver for disks whose boot sector matches the FAT16 format. `src/fs/fat/fat16/` contains the Rust FAT16 driver, its on-disk and internal types, and path lookup. It implements volume parsing and read-only open/read/seek/stat/close operations; write modes are not supported. `fstat()` reports a file's size through the filesystem driver's stat callback. The build image contains `testfiles/hello.txt` in its root directory, and file tests exercise reads and file size queries through the API. The driver has limited validation and should not be treated as robust against malformed volumes.

`src/disk/` exposes basic ATA PIO reads from the primary master drive through a disk interface. The Rust stream layer reads arbitrary byte ranges by splitting requests at sector boundaries. The boot sector's initial ATA read count is calculated from the kernel image size at build time. Both ATA paths poll the controller without a timeout or full error handling.

## Tasks and processes

`src/tasks/task.c` creates task records with a page directory, initial user-mode register state, and links them into a task list. The task interface can retrieve the current/next task and free a task, but context switching and a scheduler are not implemented.

`src/tasks/process.c` loads a file through the read-only file API, allocates a user stack, creates its task, and maps the program and stack into that task's address space. Up to `NACREOS_MAX_PROCESSES` process slots are tracked, and callers can load into the next free slot or request a specific slot. This is process-loading groundwork only: processes are not yet started or scheduled, and `process_current()` is not set by the current code.
