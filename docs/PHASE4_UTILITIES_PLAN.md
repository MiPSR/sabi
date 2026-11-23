# Phase 4: Basic Utilities Development Plan

## 1. Intermediate Goals (Sprint Roadmap)

*   **Sprint 1: File Listing Utility (`ls`)**
    *   Implement directory traversal logic in the kernel's VFS.
    *   Create a user-space `ls` binary that reads the directory contents.
    *   Format output to display file names and sizes.

*   **Sprint 2: File Content Utility (`cat`)**
    *   Implement file read operations in the VFS.
    *   Create a user-space `cat` binary that reads a file into a buffer.
    *   Output the buffer content to the terminal.

*   **Sprint 3: Command Execution & Piping**
    *   Implement a basic `exec` syscall to swap the current process image.
    *   Implement a simple pipe mechanism for connecting utilities (e.g., `ls | cat`).

## 2. Technical Requirements

### VFS Integration
- The `ls` and `cat` utilities will rely on the `Vfs::open` and `Vfs::read` functions.
- A `FileHandle` object will be used to maintain the current read position in the kernel.

### User-Space Environment
- Utilities will be compiled as `no_std` binaries.
- They will communicate with the kernel via the `SyscallDispatcher`.

## 3. Integration Plan

1.  **VFS Completion**: Finalize the `Vfs` methods for reading and listing.
2.  **Syscall Finalization**: Complete the `read` and `readdir` syscall implementations.
3.  **Binary Execution**: Implement the loader for user-space binaries.
4.  **Utility Compilation**: Compile and link the `ls` and `cat` binaries.
