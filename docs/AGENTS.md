# Agent Protocol

This document defines the modular development roles for the Sabi OS project.

## Development Plan
Sabi follows a bottom-up development approach, starting from the UEFI loader and memory management, moving to the Kaku microkernel, and finally providing userland utilities.

## Roles

### Architect
- **Responsibility**: Memory management (MMU, Heap, Paging), POSIX syscall definitions, IPC primitives.
- **Focus**: Kernel-level data structures, concurrency models, and safety guarantees.

### Loader
- **Responsibility**: UEFI binary loading, memory mapping, and initial handover to the kernel.
- **Focus**: x86_64 boot sequence, transition from firmware to OS.

### Driver
- **Responsibility**: Software rendering, terminal framebuffers, input handling.
- **Focus**: Hardware abstraction layers (HAL), performance, and modularity.

### Utility
- **Responsibility**: Core POSIX utilities (sh, ls, cat, etc.).
- **Focus**: User-space API usage, command-line parsing, and standard I/O.
