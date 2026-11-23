#![allow(dead_code)]

pub fn kernel_handover() -> ! {
    kernel::kernel_main()
}
