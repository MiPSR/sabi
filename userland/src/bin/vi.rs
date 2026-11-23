#![no_std]
#![no_main]

extern crate alloc;

use core::panic::PanicInfo;
use userland::tui::Surface;
use userland::vi::Vi;

#[no_mangle]
pub extern "C" fn main() -> i32 {
    let surface = Surface::new(80, 25);
    let mut editor = Vi::new(surface);
    let _ = &mut editor;
    0
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
