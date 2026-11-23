#![allow(dead_code)]

use alloc::vec::Vec;

pub struct MockTimer {
    pub last_tick: u64,
    pub tick_interval: u64,
}

impl MockTimer {
    pub fn new(interval: u64) -> Self {
        Self {
            last_tick: 0,
            tick_interval: interval,
        }
    }

    pub fn tick(&mut self) {
        self.last_tick += self.tick_interval;
    }
}

pub struct MockInterruptController {
    pub enabled_irqs: u64,
    pub pending_irqs: u64,
}

impl MockInterruptController {
    pub fn new() -> Self {
        Self {
            enabled_irqs: 0,
            pending_irqs: 0,
        }
    }

    pub fn enable_irq(&mut self, irq: u8) {
        self.enabled_irqs |= 1 << irq;
    }

    pub fn trigger_irq(&mut self, irq: u8) {
        if (self.enabled_irqs & (1 << irq)) != 0 {
            self.pending_irqs |= 1 << irq;
        }
    }

    pub fn acknowledge_irq(&mut self, irq: u8) -> bool {
        if (self.pending_irqs & (1 << irq)) != 0 {
            self.pending_irqs &= !(1 << irq);
            return true;
        }
        false
    }
}

pub struct MockMemoryMap {
    pub base: u64,
    pub length: u64,
    pub regions: Vec<(u64, u64, u32)>,
}

impl MockMemoryMap {
    pub fn new() -> Self {
        Self {
            base: 0,
            length: 0,
            regions: Vec::new(),
        }
    }

    pub fn add_region(&mut self, base: u64, length: u64, flags: u32) {
        self.regions.push((base, length, flags));
    }
}
