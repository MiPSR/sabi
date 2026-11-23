#![allow(dead_code)]

use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryMapEntry {
    pub base: u64,
    pub length: u64,
    pub type_flags: u64,
}

pub struct MemoryMap {
    entries: Vec<MemoryMapEntry>,
}

impl MemoryMap {
    pub unsafe fn from_uefi(ptr: *const MemoryMapEntry, len: usize) -> Self {
        if ptr.is_null() || len == 0 {
            return Self {
                entries: Vec::new(),
            };
        }

        Self {
            entries: core::slice::from_raw_parts(ptr, len).to_vec(),
        }
    }

    pub fn mock_usable_region(base: u64, length: u64) -> Self {
        Self {
            entries: alloc::vec![MemoryMapEntry {
                base,
                length,
                type_flags: 1,
            }],
        }
    }

    pub fn get_usable_regions(&self) -> &[MemoryMapEntry] {
        &self.entries
    }
}
