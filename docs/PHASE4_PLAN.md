# Phase 4: User-Space Development Plan

## 1. Intermediate Goals (Sprint Roadmap)

*   **Sprint 1: Initial RAM Disk (initrd)**
    *   Implement a simple bootloader to load a compressed initrd into memory.
    *   Create a basic `init` process that sets up the environment.

*   **Sprint 2: Terminal Driver & Framebuffer**
    *   Implement a VGA or Framebuffer terminal driver.
    *   Develop a multi-buffered terminal for smooth text output.

*   **Sprint 3: Shell Implementation (sh)**
    *   Build a basic interactive shell.
    *   Implement command parsing and execution.

*   **Sprint 4: Core Utilities**
    *   Implement `ls`: List directory contents.
    *   Implement `cat`: Read and output file content.
    *   Implement `echo`: Print strings to stdout.

## 2. Technical Requirements

### initrd Loading
- The kernel will search for a `vmlinuz` and an `initrd` file on the boot media.
- The `initrd` will be loaded into a predefined memory region and passed to the kernel.

### Terminal Driver
- The terminal will use the VGA buffer (0xB8000) or a Framebuffer device.
- It must support standard ANSI escape codes for basic formatting.

### Shell Design
- The shell will be a single-process application that forks/execs (via IPC/Syscalls) other utilities.
- It will provide a REPL (Read-Eval-Print Loop).

## 3. Integration Plan

1.  **Kernel Boot**: Loads the kernel and the `initrd`.
2.  **Init Process**: The kernel starts the first user-space process (`init`).
3.  **Driver Init**: `init` initializes the terminal driver.
4.  **Shell**: `init` spawns the shell, which becomes the primary interface for the user.
