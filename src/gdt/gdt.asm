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
    ret

section .data
gdt_descriptor:
    dw 0
    dd 0
