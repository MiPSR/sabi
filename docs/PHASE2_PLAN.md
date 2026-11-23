# Phase 2: Microkernel Development Plan

## 1. Intermediate Goals (Sprint Roadmap)

*   **Sprint 1: Kaku Message-Passing (IPC)**
    *   Define message headers and types.
    *   Implement synchronous and asynchronous IPC primitives.
    *   Create the Message Queue data structure.

*   **Sprint 2: Interrupt Handling & Timers**
    *   Implement a Programmable Interrupt Controller (PIC) abstraction.
    *   Implement the Advanced Programmable Interrupt Controller (APIC) for multi-core support.
    *   Implement a high-resolution timer for timekeeping.

*   **Sprint 3: Scheduler Core**
    *   Implement the Uniform Time Slice scheduler.
    *   Develop the Thread Control Block (TCB) and context switching logic.
    *   Create the kernel task list and priority levels.

*   **Sprint 4: Context & Concurrency**
    *   Implement kernel-level mutexes and spinlocks.
    *   Implement thread creation and synchronization APIs.
    *   Initialize multi-core support (SMP) via Application Processor (AP) wake-up.

## 2. Technical Requirements

### Kaku IPC Mechanism
- **Design**: A mailbox-style system where processes can send messages to specific "ports" managed by the microkernel.
- **Safety**: Use Rust's ownership model to ensure message buffers are valid during the handover between sender and receiver.

### Scheduling Logic
- **Time Slices**: The scheduler will use a fixed interval (e.g., 10ms) for each thread.
- **Preemption**: Interrupt-driven preemption to ensure the scheduler can switch tasks even if a thread is in a long loop.

## 3. Integration Plan

1.  **Timer Interrupt**: Fires regularly, updating the system clock.
2.  **Scheduler**: Triggered by the timer or IPC, selects the next TCB from the ready queue.
3.  **Context Switch**: Saves registers of the current TCB and loads the saved state of the next TCB.
4.  **IPC**: Blocks the sender/receiver threads and updates their status in the scheduler's ready queue.
