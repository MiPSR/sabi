# Phase 7: Kernel Testing Framework Development Plan

## 1. Intermediate Goals (Sprint Roadmap)

*   **Sprint 1: Test Runner Implementation**
    *   Develop a core test runner capable of executing multiple test cases.
    *   Implement a basic test reporting mechanism (Pass/Fail/Error).
    *   Support for test fixtures and setup/teardown logic.

*   **Sprint 2: Mock Hardware Layer**
    *   Create mock interfaces for I/O, Timers, and Interrupts.
    *   Implement a mock Memory Map for testing memory management in isolation.
    *   Support for mocking the Block Device layer.

*   **Sprint 3: Unit Tests for PMM & Scheduler**
    *   Write tests for the Physical Memory Manager (PMM) allocation logic.
    *   Write tests for the Scheduler's ready queue and task selection.
    *   Verify memory safety in the PMM's `allocate_page` and `deallocate_page`.

*   **Sprint 4: IPC Integration Tests**
    *   Test synchronous and asynchronous message passing.
    *   Verify blocking/unblocking behavior of threads in IPC.
    *   Verify message integrity across different ports.

*   **Sprint 5: Memory Safety Audits**
    *   Integrate Kani for formal verification of critical paths.
    *   Run Miri on user-space components and isolated kernel modules.

## 2. Technical Requirements

### Test Runner
- The test runner should be able to run in both `no_std` (kernel) and `std` (user-space) environments.
- It must handle panics gracefully and report the failure location.

### Mocking Strategy
- Use traits to inject dependencies (e.g., `BlockDevice` trait for mocking storage).
- Provide a way to inject mock hardware state into the kernel during initialization.

## 3. Integration Plan

1.  **Test Runner**: Provides the infrastructure for all tests.
2.  **Mock Layer**: Allows testing kernel components without real hardware.
3.  **Unit Tests**: Verify individual component logic.
4.  **Integration Tests**: Verify the interaction between components (e.g., Scheduler + IPC).
5.  **Audits**: Final verification step for safety-critical code.
