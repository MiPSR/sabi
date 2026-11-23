#![allow(dead_code)]

use crate::memory_map;

pub struct Pmm {
    pub heap_start: u64,
    pub heap_end: u64,
    pub next_free: u64,
}

impl Pmm {
    pub fn new(memory_map: &memory_map::MemoryMap) -> Self {
        // Find the first usable region from the memory map
        let mut heap_start = 0;
        let mut heap_end = 0;

        for entry in memory_map.get_usable_regions() {
            if heap_start == 0 {
                heap_start = entry.base;
                heap_end = entry.base + entry.length;
            } else {
                break; // Use the first usable region found
            }
        }

        Self {
            heap_start,
            heap_end,
            next_free: heap_start,
        }
    }

    pub fn allocate_page(&mut self, size: usize) -> Option<u64> {
        if self.next_free + size as u64 <= self.heap_end {
            let addr = self.next_free;
            self.next_free += size as u64;
            Some(addr)
        } else {
            None
        }
    }
}
