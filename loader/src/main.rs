#![no_std]
#![no_main]

mod shell;
mod uefi;

use core::ffi::c_void;
use core::panic::PanicInfo;
use shell::run_shell;
use uefi::SystemTable;

#[no_mangle]
pub extern "efiapi" fn efi_main(
    _image_handle: *mut c_void,
    system_table: *mut SystemTable,
) -> usize {
    let st = unsafe { &*system_table };
    run_shell(st)
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
