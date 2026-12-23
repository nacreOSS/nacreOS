ORG 0x7c00
BITS 16

CODE_SEG equ gdt_code - gdt_start
DATA_SEG equ gdt_data - gdt_start

%ifndef FORCE_VGA
%define FORCE_VGA 0
%endif


jmp short start
nop

; FAT16 Header
OEMIdentifier           db 'NACREOS '
BytesPerSector          dw 0x200
SectorsPerCluster       db 0x80
ReservedSectors         dw 200
FATCopies               db 0x02
RootDirEntries          dw 0x40
NumSectors              dw 0x00
MediaType               db 0xF8
SectorsPerFat           dw 0x100
SectorsPerTrack         dw 0x20
NumberOfHeads           dw 0x40
HiddenSectors           dd 0x00
SectorsBig              dd 0x773594

; Extended BPB (Dos 4.0)
DriveNumber             db 0x80
WinNTBit                db 0x00
Signature               db 0x29
VolumeID                dd 0xD105
VolumeIDString          db 'NACRE BOOT '
SystemIDString          db 'FAT16   '


start:
    jmp 0:step2

step2:
    cli ; Clear Interrupts
    mov ax, 0x00
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov sp, 0x7c00
    sti ; Enables Interrupts

%if !FORCE_VGA
    ; Query VBE mode 0x144 (1024x768x32). VGA remains active until this point.
    mov ax, 0x4f01
    mov cx, 0x0144
    mov di, 0x0600
    int 0x10
    cmp ax, 0x004f
    jne .video_failed
    test word [0x0600], 0x0001
    jz .video_failed
    test word [0x0600], 0x0080
    jz .video_failed
    cmp byte [0x0619], 32
    jne .video_failed

    ; Save { framebuffer, pitch, width, height } at physical 0x500.
    mov eax, [0x0628]
    mov [0x0500], eax
    movzx eax, word [0x0610]
    mov [0x0504], eax
    movzx eax, word [0x0612]
    mov [0x0508], eax
    movzx eax, word [0x0614]
    mov [0x050c], eax

    mov ax, 0x4f02
    mov bx, 0x4144
    int 0x10
    cmp ax, 0x004f
    jne .video_failed
    jmp .video_ready
.video_failed:
    ; Keep legacy VGA available when VBE mode 0x144 is unavailable.
    mov dword [0x0500], 0
%else
    ; Build-time fallback mode: leave BIOS VGA text mode active.
    mov dword [0x0500], 0
%endif
.video_ready:

.load_protected:
    cli
    lgdt[gdt_descriptor]
    mov eax, cr0
    or eax, 0x1
    mov cr0, eax
    jmp CODE_SEG:load32

; GDT
gdt_start:
gdt_null:
    dd 0x0
    dd 0x0

; offset 0x8
gdt_code:        ; CS SHOULD POINT TO THIS
    dw 0xffff    ; Segment limit first 0-15 bits
    dw 0         ; Base first 0-15 bits
    db 0         ; Base 16-23 bits
    db 0x9a      ; Access byte
    db 11001111b ; High 4 bit flags and the low 4 bit flags
    db 0         ; Base 24-31 bits

; offset 0x10
gdt_data:        ; DS, SS, ES, FS, GS
    dw 0xffff    ; Segment limit first 0-15 bits
    dw 0         ; Base first 0-15 bits
    db 0         ; Base 16-23 bits
    db 0x92      ; Access byte
    db 11001111b ; High 4 bit flags and the low 4 bit flags
    db 0         ; Base 24-31 bits

gdt_end:

gdt_descriptor:
    dw gdt_end - gdt_start-1
    dd gdt_start
[BITS 32]
load32:
    ; Reload the data segments with valid protected-mode selectors.
    mov ax, DATA_SEG
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov ss, ax

    ; Set a known-good stack before calling the disk reader.
    mov ebp, 0x00200000
    mov esp, ebp

    ; The kernel is loaded at 1 MiB, so enable A20 first.
    in al, 0x92
    or al, 2
    out 0x92, al

    ; rep insw must advance the destination pointer.
    cld

    mov eax, 1
    ; The build passes the kernel image's rounded-up sector count.
    mov ecx, KERNEL_SECTORS
    mov edi, 0x0100000
    call ata_lba_read
    jmp CODE_SEG:0x0100000

;;;;;;;;;;;
ata_lba_read:
    mov ebx, eax ; back up lba for later

    ; now we need to send the high 8 bits of our lba to the disk controller, port 0x1f6
    ; [START SEND]
    shr eax, 24 ; we do a shift right so that only the high 8 bits stay. (32-24=8)
    or eax, 0xe0 ; this selects the master drive (0xf0 for slave)
    mov dx, 0x1f6
    out dx, al
    ; [END SEND]

    ; now we send the total sectors to read, port 0x1f2
    ; [START SEND]
    mov eax, ecx
    mov dx, 0x1f2
    out dx, al
    ; [END SEND]

    ; send more bits of the lba to controller
    ; [START SEND]
    mov eax, ebx ; restore from bkp
    mov dx, 0x1f3
    out dx, al
    ; [END SEND]

    ; send even more bits
    ; [START SEND]
    mov dx, 0x1f4
    mov eax, ebx ; restore again.
    shr eax, 8
    out dx, al
    ; [END SEND]

    ; send high 16 bits of lba
    ; [START SEND]
    mov eax, ebx ; restore.
    mov dx, 0x1f5
    shr eax, 16; refer above if you forgot why
    out dx, al
    ; [END SEND]

    ; Tell the drive to read the requested sectors.
    mov dx, 0x1f7
    mov al, 0x20
    out dx, al

; read all sectors into mem
.next_sector:
    push ecx

; if failed go back here
.try_again:
    mov dx, 0x1f7
    in al, dx
    test al, 8
    jz .try_again

    ; read 256 words at a time.
    mov ecx, 256
    mov dx, 0x1f0
    rep insw; repeats insw <ecx> times. so 256 times. (insw reads a word from dx into extra seg edi whatever)
    pop ecx
    loop .next_sector

; end of reading sectors into mem
    ret
;;;;;;;;;;;

times 510-($ - $$) db 0
dw 0xAA55
