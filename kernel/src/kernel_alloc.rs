use crate::pmm::Pmm;
use core::alloc::{GlobalAlloc, Layout};
use core::ptr::null_mut;
use core::sync::atomic::{AtomicPtr, Ordering};

pub struct KernelAllocator {
    pmm: AtomicPtr<Pmm>,
}

impl KernelAllocator {
    pub const fn uninitialized() -> Self {
        Self {
            pmm: AtomicPtr::new(null_mut()),
        }
    }

    pub fn init(&self, pmm: *mut Pmm) {
        self.pmm.store(pmm, Ordering::SeqCst);
    }
}

unsafe impl GlobalAlloc for KernelAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pmm = self.pmm.load(Ordering::SeqCst);
        if pmm.is_null() {
            return null_mut();
        }

        let size = layout.size().max(layout.align()).next_power_of_two();
        (*pmm)
            .allocate_page(size)
            .map_or(null_mut(), |addr| addr as *mut u8)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let pmm = self.pmm.load(Ordering::SeqCst);
        if !pmm.is_null() && !ptr.is_null() {
            (*pmm).deallocate_page(ptr as u64, layout.size());
        }
    }
}

#[global_allocator]
pub static GLOBAL_ALLOCATOR: KernelAllocator = KernelAllocator::uninitialized();

pub fn init_allocator(pmm: *mut Pmm) {
    GLOBAL_ALLOCATOR.init(pmm);
}
