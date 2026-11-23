# Phase 5: Debugging & Observability Development Plan

## 1. Intermediate Goals (Sprint Roadmap)

*   **Sprint 1: Kernel Logging System**
    *   Implement a multi-level logger (Debug, Info, Warn, Error).
    *   Support different outputs: Serial Port (UART), Framebuffer, and Memory Buffer.
    *   Implement a circular buffer for logs to prevent blocking.

*   **Sprint 2: Memory Profiling & Leak Detection**
    *   Add tracking to the `Pmm` to monitor allocation sizes and frequencies.
    *   Implement a "Poison" system to mark freed memory with a specific pattern.

*   **Sprint 3: Performance Profiling (Tracing)**
    *   Implement high-resolution timestamping using the TSC (Time Stamp Counter).
    *   Create a way to record execution time for specific kernel functions (hotspots).

*   **Sprint 4: Debugging Symbols & Breakpoints**
    *   Implement a basic software breakpoint mechanism.
    *   Add a way to print the current register state and stack trace on panic.

## 2. Technical Requirements

### Logging Mechanism
- The logger must be thread-safe using the `Spinlock` primitive.
- It should support different "Tags" to identify which kernel module produced the log.

### Observability
- All major state transitions (Context Switches, IPC Messages, Page Faults) should be optionally traceable.
- A "Debug Console" should be accessible via a dedicated serial port for remote debugging.

## 3. Integration Plan

1.  **Logger Core**: Provide the basic logging API used by all other modules.
2.  **Tracing**: Integrate tracing into the Scheduler and IPC modules.
3.  **Diagnostics**: Add memory and thread summaries to the `kernel_main` initialization.
