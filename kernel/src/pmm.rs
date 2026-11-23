#![allow(dead_code)]

use crate::memory_map::MemoryMap;

pub struct Pmm {
    pub heap_start: u64,
    pub heap_end: u64,
    pub next_free: u64,
    pub total_allocations: usize,
    pub total_freed: usize,
    pub current_usage: usize,
}

impl Pmm {
    pub fn new(memory_map: &MemoryMap) -> Self {
        let mut heap_start = 0;
        let mut heap_end = 0;

        for entry in memory_map.get_usable_regions() {
            if heap_start == 0 {
                heap_start = entry.base;
                heap_end = entry.base + entry.length;
                break;
            }
        }

        Self {
            heap_start,
            heap_end,
            next_free: heap_start,
            total_allocations: 0,
            total_freed: 0,
            current_usage: 0,
        }
    }

    pub fn allocate_page(&mut self, size: usize) -> Option<u64> {
        if self.next_free + size as u64 <= self.heap_end {
            let addr = self.next_free;
            self.next_free += size as u64;
            self.total_allocations += 1;
            self.current_usage += size;
            Some(addr)
        } else {
            None
        }
    }

    pub unsafe fn deallocate_page(&mut self, addr: u64, size: usize) {
        core::ptr::write_bytes(addr as *mut u8, 0xAA, size);
        self.total_freed += 1;
        self.current_usage = self.current_usage.saturating_sub(size);
    }
}
