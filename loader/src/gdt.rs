#![allow(dead_code)]

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct GdtEntry {
    pub limit: u16,
    pub base: u32,
    pub access: u8,
    pub flags: u8,
    pub descriptor_table: u16,
}

impl GdtEntry {
    pub const fn new(base: u32, limit: u16, access: u8, flags: u8, descriptor_table: u16) -> Self {
        Self {
            limit,
            base,
            access,
            flags,
            descriptor_table,
        }
    }
}

pub struct Gdt {
    pub entries: [GdtEntry; 3],
}

impl Gdt {
    pub const fn new() -> Self {
        Self {
            entries: [
                GdtEntry::new(0, 0, 0, 0, 0),       // Null descriptor
                GdtEntry::new(0, 0, 0x08, 0x9A, 0), // Kernel Code (Base 0, Limit 0xFFFFF, Access 0x9A, Flags 0x9A)
                GdtEntry::new(0, 0, 0x92, 0x92, 0), // Kernel Data (Base 0, Limit 0xFFFFF, Access 0x92, Flags 0x92)
            ],
        }
    }
}

pub unsafe fn load_gdt(gdt: *const Gdt) {
    let selector: u16 = 0x08;
    core::arch::asm!(
        "lgdt [{ldt_ptr}]",
        "mov ax, {selector:x}",
        "mov ds, ax",
        "mov es, ax",
        "mov fs, ax",
        "mov gs, ax",
        "mov ss, ax",
        ldt_ptr = in(reg) (gdt as *const u16),
        selector = in(reg) selector,
    );
}
