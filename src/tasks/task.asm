[BITS 32]

section .asm
global task_enter_user

; void task_enter_user(const struct task_registers *regs) - never returns
task_enter_user:
    cli                     ; iret restores IF from the saved flags
    mov ebx, [esp + 4]      ; ebx = regs

    ; frame that iret pops when going to Ring 3
    push dword [ebx + 44]   ; ss
    push dword [ebx + 40]   ; esp
    push dword [ebx + 36]   ; eflags
    push dword [ebx + 32]   ; cs
    push dword [ebx + 28]   ; eip

    mov ax, [ebx + 44]      ; user data selector
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax

    mov edi, [ebx + 0]
    mov esi, [ebx + 4]
    mov ebp, [ebx + 8]
    mov edx, [ebx + 16]
    mov ecx, [ebx + 20]
    mov eax, [ebx + 24]
    mov ebx, [ebx + 12]     ; last, since ebx held the pointer
    iret