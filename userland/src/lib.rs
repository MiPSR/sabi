#![no_std]

extern crate alloc;

mod allocator;

#[global_allocator]
pub static GLOBAL_ALLOCATOR: allocator::BumpAllocator = allocator::BumpAllocator::new();

pub mod buffer;
pub mod input;
pub mod tui;
pub mod vi;
