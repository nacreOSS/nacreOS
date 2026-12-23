<h1 align="center">
nacreOS
</h1>
<p align="center">
A small x86 hobby operating system built from the ground up.
nacreOS currently boots through BIOS into 32-bit protected mode and brings up a C kernel with VGA text output,
interrupt handling, a kernel heap, paging, a read-only FAT16 filesystem, and task/process loading foundations.
Task scheduling and userspace program execution remain future work.
</p>

## Progress

- [x] BIOS boot sector enters 32-bit protected mode and loads the kernel from disk.
- [x] Assembly entry sets up the stack and calls the C kernel.
- [x] Rust GDT setup loads kernel and user code/data descriptors.
- [x] VGA text output supports strings, newlines, and color attributes.
- [x] Kernel panic path prints a diagnostic and halts.
- [x] IDT is initialized and loaded, with assembly stubs for IRQ handling.
- [x] x86 port-I/O helpers and a freestanding `memset` are available to the kernel.
- [x] Master PIC setup enables interrupts; the keyboard IRQ handler prints a diagnostic.
- [x] Basic ATA PIO disk reads are exposed through a disk abstraction for the primary master drive.
- [x] Basic heap implementation using one byte per entry. Each entry stores its state, if it is first and if it has following blocks.
- [x] Paging setup builds an identity map of the 4 GiB address space with 4 KiB pages, loads the page directory into CR3, and enables paging in CR0.
- [x] Paging helpers align addresses and map individual pages and page ranges into a directory.
- [x] Freestanding Rust string helpers provide byte length, copying, and bounded/unbounded comparisons; terminal output uses the Rust length helper.
- [x] Bounded drive-path parsing builds and frees linked path components.
- [x] VGA test reporting runs per-module checks for strings, memory, path parsing, heaps, disks, paging, and status values.
- [x] Added a VFS to abstract calls to individual fs drivers.
- [x] FAT16 filesystem driver supports mounting, path lookup, and read-only file access through the file API.
- [x] File metadata API reports file sizes through the filesystem driver's stat callback.
- [x] Task structures hold a page directory, initial user-mode register state, and task-list links.
- [x] Process loader reads a binary through the file API, allocates a stack, and maps both into a task address space; scheduling and execution are not implemented yet.

## Build and run

Requires the `i686-elf` toolchain in `../cross/bin`, NASM, QEMU, and Rust with the `i686-unknown-linux-gnu` target installed (`rustup target add i686-unknown-linux-gnu`).

```sh
./build.sh cb   # clean, then build
./build.sh cbr  # clean, build, then run
./build.sh cbd  # clean, build, then run with gdb attached
```

Build options can be set as environment variables before the command:

```sh
VGA=1 ./build.sh cb             # force BIOS VGA text mode instead of trying VBE
SKIP_TESTFILES=1 ./build.sh b   # do not mount the image or copy testfiles/hello.txt
```
