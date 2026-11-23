#![allow(dead_code)]

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct IdtEntry {
    pub offset_low: u16,
    pub selector: u16,
    pub ist: u8,
    pub flags: u8,
    pub offset_mid: u16,
    pub offset_high: u8,
    pub segment_limit: u16,
}

impl IdtEntry {
    pub const fn new(offset: u64, selector: u16, ist: u8, flags: u8, limit: u16) -> Self {
        Self {
            offset_low: (offset as u16) & 0xFFFF,
            selector,
            ist,
            flags,
            offset_mid: ((offset >> 16) & 0xFFFF) as u16,
            offset_high: ((offset >> 24) & 0xFF) as u8,
            segment_limit: limit,
        }
    }
}

pub struct Idt {
    pub entries: [IdtEntry; 256],
}

impl Idt {
    pub const fn new() -> Self {
        let entries = [IdtEntry::new(0, 0, 0, 0, 0); 256];
        // We will fill this with actual ISRs
        Self { entries }
    }
}

pub unsafe fn load_idt(idt: *const Idt) {
    core::arch::asm!(
        "lidt [{ldt_ptr}]",
        ldt_ptr = in(reg) (idt as *const u16),
    );
}
