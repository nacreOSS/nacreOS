# Boot and Build

## Boot path

The BIOS starts `src/boot/boot.asm` at `0x7c00`. The boot sector sets up a GDT, enters 32-bit protected mode, enables A20, and reads the kernel image starting at LBA 1 from the primary ATA drive into physical address 1 MiB. The Makefile calculates the sector count by rounding the kernel file size up to a 512-byte boundary and passes it to NASM. The loader then transfers control to the kernel, whose entry establishes a stack at 2 MiB and calls `kernel_main`.

The Makefile builds a disk image from the boot sector and kernel image, pads the boot portion to a sector boundary, then appends a 16 MiB zero-filled region. It mounts the image as a FAT volume and copies `testfiles/hello.txt` and `testfiles/blank.bin` into its root directory. `blank.bin` is assembled from `programs/blank.asm` and is the first demonstration user program. The boot read count is based on the actual kernel size. The loader polls the ATA status register without a timeout or explicit error handling. Image creation currently uses `sudo` to mount and unmount the image at `/mnt/d`.

During kernel initialization, the GDT, TSS, IDT, heap, paging, filesystem, and disk subsystem are set up. The kernel then loads `0:/blank.bin`, switches to the task's page directory, and enters it through an `iret`-built Ring 3 register frame. The demo calls syscall 1 (`int 0x80`) to print `Hello from userland!`, then loops in user mode.

## Build and run

Requires the `i686-elf` toolchain in `../cross/bin`, NASM, QEMU, and Rust with the `i686-unknown-linux-gnu` target installed. Install that Rust target with `rustup target add i686-unknown-linux-gnu`. Rust emits a 32-bit i686 object for the kernel; the final image is still linked freestanding by `i686-elf-gcc` and does not link a Linux runtime. `build.sh` resolves `../cross` relative to the working directory, adds its `bin/` directory to `PATH`, and invokes the Makefile.

When invoking `make` directly, ensure the cross-compiler tools are in `PATH`, for example `export PATH="$(readlink -f ../cross)/bin:$PATH"`. The Rust compiler and target can also be overridden when invoking make, for example `make RUSTC=rustc RUST_TARGET=i686-unknown-linux-gnu build`.

```sh
./build.sh cb   # clean, then build
./build.sh cbr  # clean, build, then run
./build.sh cbd  # clean, build, then run with GDB attached
```

Set `VGA=1` to force VGA text mode instead of VBE, for example `VGA=1 ./build.sh cb`. Set `SKIP_TESTFILES=1` to skip mounting the image and copying `testfiles/hello.txt`. The Makefile can also be invoked directly with `make build`, `make run`, `make clean`, and `make format`. `make run` rebuilds as needed and starts `qemu-system-i386` with `bin/os.bin` as its disk. Generated binaries and intermediate objects are placed in `bin/` and `build/`.

## Relevant files

| Path | Role |
| --- | --- |
| `src/boot/boot.asm` | BIOS boot sector, protected-mode transition, and initial ATA read. |
| `src/kernel.asm` | 32-bit entry, stack setup, PIC remapping, and call into C. |
| `src/kernel.c` | Kernel subsystem initialization. |
| `src/linker.ld` | Places the flat kernel image at 1 MiB. |
| `Makefile`, `build.sh` | Build the boot sector, kernel, disk image, and optionally run QEMU. |
