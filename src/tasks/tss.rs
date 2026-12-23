#![no_std]

/// 32-bit x86 hardware task state segment.
#[repr(C, packed)]
struct Tss {
    backlink: u32,
    esp0: u32,
    ss0: u32,
    esp1: u32,
    ss1: u32,
    esp2: u32,
    ss2: u32,
    cr3: u32,
    eip: u32,
    eflags: u32,
    eax: u32,
    ecx: u32,
    edx: u32,
    ebx: u32,
    esp: u32,
    ebp: u32,
    esi: u32,
    edi: u32,
    es: u32,
    cs: u32,
    ss: u32,
    ds: u32,
    fs: u32,
    gs: u32,
    ldt: u32,
    trap: u16,
    iomap_base: u16,
}

const EMPTY_TSS: Tss = Tss {
    backlink: 0,
    esp0: 0,
    ss0: 0,
    esp1: 0,
    ss1: 0,
    esp2: 0,
    ss2: 0,
    cr3: 0,
    eip: 0,
    eflags: 0,
    eax: 0,
    ecx: 0,
    edx: 0,
    ebx: 0,
    esp: 0,
    ebp: 0,
    esi: 0,
    edi: 0,
    es: 0,
    cs: 0,
    ss: 0,
    ds: 0,
    fs: 0,
    gs: 0,
    ldt: 0,
    trap: 0,
    iomap_base: core::mem::size_of::<Tss>() as u16,
};

static mut TSS: Tss = EMPTY_TSS;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn tss_init(kernel_stack_top: u32, kernel_data_selector: u32) {
    let mut tss = EMPTY_TSS;
    tss.esp0 = kernel_stack_top;
    tss.ss0 = kernel_data_selector;
    tss.iomap_base = core::mem::size_of::<Tss>() as u16;
    unsafe { TSS = tss };
}

#[unsafe(no_mangle)]
pub extern "C" fn tss_base() -> u32 {
    core::ptr::addr_of_mut!(TSS) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn tss_limit() -> u32 {
    (core::mem::size_of::<Tss>() - 1) as u32
}
