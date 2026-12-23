#![no_std]

const GDT_ENTRIES: usize = 6;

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
}

static mut GDT: [GdtEntry; GDT_ENTRIES] = [
    GdtEntry::NULL,
    GdtEntry::new(0x0, 0xFFFF_FFFF, 0x9A),
    GdtEntry::new(0x0, 0xFFFF_FFFF, 0x92),
    GdtEntry::new(0x0, 0xFFFF_FFFF, 0xf8),
    GdtEntry::new(0x0, 0xFFFF_FFFF, 0xf2),
    GdtEntry::NULL, // Reserved for the TSS descriptor until its slots are added.
                    // GdtEntry::new( , ,0xE9),

                    // {.base = (uint32_t)&tss, .limit=sizeof(tss), .type = 0xE9}      // TSS Segment
];

unsafe extern "C" {
    fn gdt_load(base: u32, size: u16);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gdt_init(tss_base: u32, tss_limit: u32) {
    // Keep these inputs at the GDT boundary so the TSS descriptor can be
    // added here when its slots are enabled.
    let _ = (tss_base, tss_limit);
    let size = core::mem::size_of::<[GdtEntry; GDT_ENTRIES]>() as u16;
    unsafe { gdt_load(core::ptr::addr_of!(GDT) as u32, size) };
}
