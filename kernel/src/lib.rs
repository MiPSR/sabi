#![no_std]

extern crate alloc;

mod concurrency;
mod ext4;
mod ext4_inode;
mod hardening;
mod initrd;
mod ipc;
mod journaling;
mod kernel_alloc;
mod linear_block_device;
mod log;
mod memory_map;
mod message_queue;
mod mock_hardware;
mod paging;
mod perf;
mod pmm;
mod request_queue;
mod scheduler;
mod shell;
mod storage;
mod syscall;
mod terminal;
mod test_framework;
mod test_suite;
mod timer;
mod vfs;
mod virtio_block;

pub extern "C" fn kernel_main() -> ! {
    let memory_map = memory_map::MemoryMap::mock_usable_region(0x100000, 16 * 1024 * 1024);
    let mut pmm = pmm::Pmm::new(&memory_map);

    kernel_alloc::init_allocator(&mut pmm);

    let hardening = hardening::build_hardening_config();
    hardening::apply_hardening(&hardening);

    perf::record_sample(perf::PerfSample::new("boot", 0, 0));

    unsafe {
        initrd::init_initrd(0x100000, 0x10000);
        terminal::init_terminal(core::ptr::null_mut(), 80, 25);
    }

    log::init_logger(1024);

    loop {}
}
