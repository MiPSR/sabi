#![allow(dead_code)]

pub struct Terminal {
    pub framebuffer: *mut u32,
    pub width: usize,
    pub height: usize,
}

impl Terminal {
    pub fn new(fb: *mut u32, width: usize, height: usize) -> Self {
        Self {
            framebuffer: fb,
            width,
            height,
        }
    }

    pub fn print(&self, msg: &str) {
        // Placeholder for printing to framebuffer
        // In a real implementation, we would iterate through characters
        // and write to the framebuffer memory.
        let _ = msg;
    }
}

pub static mut GLOBAL_TERMINAL: Option<Terminal> = None;

pub unsafe fn init_terminal(fb: *mut u32, width: usize, height: usize) {
    GLOBAL_TERMINAL = Some(Terminal::new(fb, width, height));
}
