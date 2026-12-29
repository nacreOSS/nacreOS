# NacreOS

NacreOS is a small x86 hobby operating system built from the ground up. It currently boots through BIOS into 32-bit protected mode and initializes a freestanding C kernel with VGA or framebuffer output, a kernel heap, disk reads, interrupt handling, paging, FAT16 file access, and an initial Ring 3 process.

## Wiki pages

- [Boot and Build](Boot-and-Build) — boot flow, image layout, prerequisites, and commands.
- [Subsystems](Subsystems) — current status and known limits of memory, paging, interrupts, disk I/O, VFS, and FAT16.
- [Roadmap](Roadmap) — the next implementation slices and their acceptance goals.
- [Publishing the Wiki](Publishing-the-Wiki) — how the docs publishing workflow is triggered and authenticated.

This is an experimental learning project. The current hardware setup is intentionally simple and has not been validated across a broad range of machines.
