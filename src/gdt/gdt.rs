#![no_std]

const GDT_ENTRIES: usize = 6;
const TSS_INDEX: usize = 5; // selector 0x28

#[repr(transparent)]
#[derive(Clone, Copy)]
struct GdtEntry([u8; 8]);

impl GdtEntry {
    const NULL: Self = Self([0; 8]);

    const fn new(base: u32, limit: u32, access: u8) -> Self {
        let mut entry = [0; 8];
        let (encoded_limit, flags) = if limit > 0xFFFFF {
            (limit >> 12, 0xC0)
        } else {
            (limit, 0x40)
        };

        entry[0] = encoded_limit as u8;
        entry[1] = (encoded_limit >> 8) as u8;
        entry[2] = base as u8;
        entry[3] = (base >> 8) as u8;
        entry[4] = (base >> 16) as u8;
        entry[5] = access;
        entry[6] = flags | ((encoded_limit >> 16) as u8 & 0x0F);
        entry[7] = (base >> 24) as u8;
        Self(entry)
    }

    /// Available 32-bit TSS: present, DPL 0, byte granularity.
    const fn tss(base: u32, limit: u32) -> Self {
        let mut entry = Self::new(base, limit, 0x89);
        entry.0[6] &= 0x0F; // the D/B flag must be clear for a TSS
        entry
    }
}

static mut GDT: [GdtEntry; GDT_ENTRIES] = [
    GdtEntry::NULL,
    GdtEntry::new(0x0, 0xFFFF_FFFF, 0x9A), // 0x08 kernel code
    GdtEntry::new(0x0, 0xFFFF_FFFF, 0x92), // 0x10 kernel data
    GdtEntry::new(0x0, 0xFFFF_FFFF, 0xFA), // 0x1B user code
    GdtEntry::new(0x0, 0xFFFF_FFFF, 0xF2), // 0x23 user data
    GdtEntry::NULL,                        // 0x28 TSS, filled in by gdt_init
];

unsafe extern "C" {
    fn gdt_load(base: u32, size: u16);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gdt_init(tss_base: u32, tss_limit: u32) {
    let size = core::mem::size_of::<[GdtEntry; GDT_ENTRIES]>() as u16;
    unsafe {
        (*core::ptr::addr_of_mut!(GDT))[TSS_INDEX] = GdtEntry::tss(tss_base, tss_limit);
        gdt_load(core::ptr::addr_of!(GDT) as u32, size);
    }
}