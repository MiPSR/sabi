#![allow(dead_code, unused_variables)]

pub struct PageTable {
    pub entries: [u64; 512],
}

impl PageTable {
    pub const fn new() -> Self {
        Self { entries: [0; 512] }
    }

    pub unsafe fn map(table: &mut PageTable, virtual_addr: u64, physical_addr: u64, flags: u64) {
        // To be implemented
    }
}
