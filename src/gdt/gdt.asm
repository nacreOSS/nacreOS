[BITS 32]

section .text
global gdt_load

; cdecl: gdt_load(base: u32, size: u16)
gdt_load:
    mov eax, [esp + 4]
    mov [gdt_descriptor + 2], eax
    mov ax, [esp + 8]
    dec ax
    mov [gdt_descriptor], ax
    lgdt [gdt_descriptor]

    ; refresh the cached descriptors from the new table
    mov ax, 0x10
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov ss, ax
    jmp 0x08:.reload_cs     ; only a far transfer reloads CS
.reload_cs:
    ret

section .data
gdt_descriptor:
    dw 0
    dd 0