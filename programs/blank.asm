; nacreOS user program: prints a message, then counts forever in Ring 3
[BITS 32]
org 0x400000

start:
    mov eax, 1              ; system call 1: print
    mov ebx, message        ; argument: address of the text
    int 0x80                ; ask the kernel

    xor eax, eax
.loop:
    inc eax
    jmp .loop

message: db "Hello from userland!", 0