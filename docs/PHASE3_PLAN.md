# Phase 3: Standard Library Development Plan

## 1. Intermediate Goals (Sprint Roadmap)

*   **Sprint 1: Core Memory Management (Allocator)**
    *   Implement a global `alloc` allocator using the `Pmm` and `PageTable` structures.
    *   Support `Box`, `Vec`, and `String` via the `alloc` crate.

*   **Sprint 2: Basic System API (Syscalls)**
    *   Implement the syscall dispatch table.
    *   Develop wrappers for `exit`, `fork`, `exec`, `brk`, and `mmap`.
    *   Establish the `libc` compatibility layer for user-space.

*   **Sprint 3: File System Primitives (VFS)**
    *   Implement the Virtual File System (VFS) layer.
    *   Develop basic inode and dentry structures.
    *   Implement a simple "RamDisk" for initial storage.

*   **Sprint 4: Standard I/O & Concurrency**
    *   Implement `stdin`, `stdout`, and `stderr` using the terminal driver.
    *   Provide thread synchronization primitives (`Mutex`, `RwLock`) for user-space.
    *   Implement `std::io` traits for common types.

## 2. Technical Requirements

### Allocator Requirements
- The allocator must be thread-safe (using spinlocks).
- It must interface with the kernel's `pmm::Pmm` to request new pages.

### Syscall Interface
- Use the `syscall` instruction for entry.
- Use registers (RDI, RSI, RDX, R10, R8, R9) to pass arguments.
- Return values should be placed in RAX.

### VFS Design
- Abstract file operations into a set of function pointers (vtable).
- Support multiple filesystem types (initially only RamDisk).

## 3. Integration Plan

1.  **Alloc**: Provides the memory foundation for all subsequent std library types.
2.  **Syscalls**: Exposes the kernel's capabilities (Paging, IPC, Drivers) to user-space.
3.  **VFS**: Provides the storage abstraction.
4.  **Std Lib**: Combines all the above to provide the standard Rust/C environment.
