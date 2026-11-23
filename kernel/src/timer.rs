#![allow(dead_code)]

pub struct Timer {
    pub frequency: u64,
    pub last_tick: u64,
}

impl Timer {
    pub fn new(frequency: u64) -> Self {
        Self {
            frequency,
            last_tick: 0,
        }
    }

    pub fn tick(&mut self) {
        self.last_tick += 1;
    }
}
