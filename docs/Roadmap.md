# Roadmap

Work in small slices and check off an item only once its behavior has been verified. Keep the first version single-CPU, single-address-space, and deliberately small.

## 1. Make boot and disk loading robust

- [ ] Check ATA status and error bits, add timeouts, and report failed reads instead of polling forever.
- [ ] Replace the fixed 100-sector load with a size-aware kernel image layout and validate that the image fits its destination region.
- [ ] Document the load address, image layout, and supported emulator/device assumptions in one place.
- [ ] Acceptance: a clean QEMU boot reaches the C kernel, and a missing or failing disk produces a visible error rather than a silent hang.

## 2. Improve kernel diagnostics

- [ ] Add serial output and a small formatting layer for early boot and panic messages.
- [ ] Add a common panic path and useful exception reports, including the exception number and saved instruction pointer.
- [ ] Acceptance: serial output remains useful when VGA output or paging setup fails, and deliberate faults have understandable reports.

## 3. Establish CPU exceptions and physical memory management

- [ ] Replace the current exception halt stubs with per-exception handlers that report saved state; retain a safe halt for fatal faults.
- [ ] Obtain a physical memory map from the bootloader and reserve the kernel, boot data, VGA, and firmware regions.
- [ ] Implement a physical frame allocator with bounds checks and allocation/free diagnostics.
- [ ] Acceptance: divide-by-zero and invalid-opcode faults report useful state; allocated and freed frame counts return to their starting value.

## 4. Extend paging safely

- [x] Build 4 KiB page tables and enable paging with an initial identity map.
- [ ] Base mappings on available physical memory and explicitly map the kernel, stack, boot data, VGA memory, and required devices.
- [ ] Add validated map, unmap, and translate helpers, permission checks, and TLB invalidation when active mappings change.
- [ ] Add a page-fault handler that reports CR2 and the error code.
- [ ] Acceptance: mapped addresses work, and an intentional unmapped access reports a page fault without corrupting state.

## 5. Add timer interrupts and task switching

- [x] Remap and initialize the PIC and acknowledge IRQs.
- [x] Install kernel/user GDT segments and a TSS for Ring 0 stack switching.
- [x] Create task address spaces and enter the first process in Ring 3.
- [x] Add syscall gate `0x80` and a bounded print syscall for the initial user program.
- [ ] Program the PIT to a documented tick rate and add a timer handler.
- [ ] Add task structures, dedicated kernel stacks, cooperative switching, and a simple round-robin scheduler.
- [ ] Add preemption only after cooperative switching is stable; document synchronization rules for interrupt context.
- [ ] Acceptance: multiple tasks make interleaved progress and timer interrupts continue without corrupting state.

## 6. Add a filesystem

- [x] Provide a basic ATA PIO disk abstraction for reading sectors from the primary master drive.
- [ ] Define a narrow VFS interface and begin with an in-memory filesystem.
- [ ] Add directory/file nodes, path traversal, and clear errors for missing paths and invalid operations.
- [ ] Add a small initial RAM filesystem and self-checks for create/write/read/list behavior.
- [ ] After the VFS is stable, add an on-disk format and keep its parser separate from path handling.
- [ ] Acceptance: the kernel can list and read known files through the VFS; writable data survives a QEMU reboot if persistent storage is implemented.

## 7. Add an interactive kernel shell

- [ ] Expand keyboard handling from the current diagnostic into PS/2 input and a line editor for printable characters, backspace, and enter.
- [ ] Add a prompt, tokenizer, documented input limits, and `help`, `echo`, `clear`, `mem`, `tasks`, `ls`, and `cat` commands.
- [ ] Keep shell commands separate from input handling and route file commands through the VFS.
- [ ] Acceptance: after boot, a user can type commands, inspect memory/tasks, and list/read files.

## 8. Consolidate a usable milestone

- [ ] Document supported toolchain versions, image layout, serial setup, emulator assumptions, and current system limits.
- [ ] Add a clean-build smoke check and debug self-checks for the core subsystems.
- [ ] Acceptance: another contributor can clone, build, boot, and understand the implemented subsystem boundaries from the documentation.
