#![allow(dead_code)]

pub struct MemoryMapEntry {
    pub base: u64,
    pub length: u64,
    pub type_flags: u64,
}

pub struct MemoryMap {
    pub entries: &'static [MemoryMapEntry],
}

impl MemoryMap {
    pub unsafe fn from_uefi(ptr: *const u64, len: usize) -> Self {
        if ptr.is_null() || len == 0 {
            return Self { entries: &[] };
        }

        let entries = core::slice::from_raw_parts(ptr as *const MemoryMapEntry, len);
        Self { entries }
    }

    pub fn get_usable_regions(&self) -> &[MemoryMapEntry] {
        // In a real implementation, we'd filter and return a new list.
        // For the foundation, we return the raw entries to be filtered by the PMM.
        self.entries
    }
}
