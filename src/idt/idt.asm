section .asm

extern int21h_handler
extern irq_master_handler
extern irq_slave_handler
extern syscall_handler

global int21h
global idt_load
global no_interrupt
global irq_master
global irq_slave
global int80h
global exception_halt
global enable_interrupts
global disable_interrupts

enable_interrupts:
    sti
    ret

disable_interrupts:
    cli
    ret

idt_load:
    push ebp
    mov ebp, esp

    ; this is where the fn begins. everything outside is how we make it c compatible
    mov ebx, [ebp+8]
    lidt [ebx]
    ; done

    pop ebp
    ret

int21h:
    pushad
    call int21h_handler
    popad
    iret

no_interrupt:
    iret

irq_master:
    pushad
    call irq_master_handler
    popad
    iret

irq_slave:
    pushad
    call irq_slave_handler
    popad
    iret

; system call entry: int 0x80
int80h:
    push ds                 ; save the user segments
    push es
    push fs
    push gs
    pushad                  ; save the general registers

    mov ax, 0x10            ; switch to kernel data segments
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    cld

    push esp                ; argument: pointer to the saved registers
    call syscall_handler
    add esp, 4

    popad
    pop gs
    pop fs
    pop es
    pop ds
    iret

exception_halt:
    cli
.halt:
    hlt
    jmp .halt