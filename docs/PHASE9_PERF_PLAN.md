# Phase 9: Performance Optimizations Plan

## 1. Targets
- Allocator fast paths.
- Scheduler queue operations.
- IPC queue enqueue/dequeue.
- VFS metadata lookups.

## 2. Approach
- Measure first, then trim allocations and copies.
- Prefer fixed-size structures in hot paths.
- Keep cache-line sensitive state isolated.

## 3. Metrics
- Boot-time initialization latency.
- IPC enqueue/dequeue cycles.
- Scheduler selection cycles.
- Heap allocation pressure under editor workloads.
