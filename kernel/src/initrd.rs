#![allow(dead_code)]

pub struct Initrd {
    pub base: u64,
    pub size: usize,
}

impl Initrd {
    pub fn new(base: u64, size: usize) -> Self {
        Self { base, size }
    }

    pub fn get_ptr(&self, offset: usize) -> *const u8 {
        (self.base + offset as u64) as *const u8
    }
}

pub static mut GLOBAL_INITRD: Option<Initrd> = None;

pub unsafe fn init_initrd(base: u64, size: usize) {
    GLOBAL_INITRD = Some(Initrd::new(base, size));
}
