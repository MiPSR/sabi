# Memory Safety Audit Plan

## Scope
- PMM allocation and deallocation accounting.
- Scheduler ready-queue state transitions.
- IPC queue capacity and message integrity.
- Block device bounds checks.

## Tooling
- `cargo miri test` for host-testable crates and pure Rust modules.
- `cargo kani` for bounded verification of allocator, queue, and scheduler invariants.
- Manual unsafe audit for boot, paging, interrupt, and device-driver boundaries.

## Required Invariants
- PMM never allocates outside usable memory ranges.
- PMM accounting never underflows.
- IPC queues never exceed configured capacity.
- Scheduler never selects a task absent from the ready queue.
- Block reads and writes never exceed backing storage bounds.

## Notes
- Hardware-facing code remains `no_std` and Rust-only.
- Unsafe blocks must be isolated and justified before production hardening.
