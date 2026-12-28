ENTRY(_start)
OUTPUT_FORMAT(binary)
SECTIONS
{
  . = 1M;
  .text : ALIGN(4096) { *(.text .text.*) }
  .rodata : ALIGN(4096) { *(.rodata .rodata.*) }
  .data : ALIGN(4096) { *(.data .data.*) }
  /* .bss stays before .asm so its zeros are stored in the flat binary */
  .bss : ALIGN(4096) { *(COMMON) *(.bss .bss.*) }
  .asm : ALIGN(4096) { *(.asm) }
  kernel_end = .;
  ASSERT(kernel_end - 1M <= 199 * 512, "kernel overlaps the FAT16 area")
}