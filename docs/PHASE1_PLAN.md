# Phase 1: Foundation Development Plan

## 1. Intermediate Goals (Sprint Roadmap)

*   **Sprint 1: Toolchain & Target Configuration**
    *   Define `target.json` for `x86_64-unknown-none` (no_std, UEFI).
    *   Configure cross-compilation toolchain to link with `target_feature = "+crt- Mesa"` (or similar for bare metal).
    *   Establish `cargo` profiles for optimal size and debuggability.

*   **Sprint 2: Boot Environment Verification**
    *   Develop a minimal UEFI application in Rust.
    *   Verify the build pipeline produces a valid `.EFI` binary.
    *   Execute via QEMU/OVMF to output a "Hello World" string to the framebuffer.

*   **Sprint 3: Low-Level CPU Core**
    *   Implement the Global Descriptor Table (GDT) for segment registers.
    *   Implement the Interrupt Descriptor Table (IDT) for exception handling.
    *   Write assembly stubs for Interrupt Service Routines (ISRs).

*   **Sprint 4: Memory Management Foundation**
    *   Parse the UEFI Memory Map into a usable internal data structure.
    *   Implement a Physical Memory Manager (PMM) using a bitmap or stack-based allocator.
    *   Initialize 4-level paging structures (PML4, PDPT, PD, PT).

*   **Sprint 5: Kernel Handover**
    *   Implement the `ExitBootServices` call wrapper.
    *   Define the kernel entry point and stack pointer initialization.
    *   Establish the transition from UEFI boot services to the Kaku microkernel core.

## 2. Technical Requirements

### Memory Map Data Structures
The kernel will maintain a `MemoryMap` structure to represent UEFI's `MEMORY_DESCRIPTOR`:
*   `base_address`: 64-bit start address.
*   `length`: 64-bit size.
*   `type`: Enum (e.g., `BootService`, `Reserved`, `Usable`).
*   `reserved`: Boolean flag for hardware/firmware-locked regions.

### No_std Handover Mechanism
Control handover will occur via a direct jump to the kernel entry point following `ExitBootServices`.
*   **State Preservation**: The loader will pass a pointer to the `MemoryMap` and the kernel's `Entry` structure (containing the heap start/end) via registers (RDI, RSI).
*   **Stack**: The loader will pre-allocate a page-aligned stack and set the `RSP` before the final jump.

## 3. Integration Plan

1.  **Loader Initialization**: UEFI initializes the CPU and passes the `MemoryMap`.
2.  **PMM Setup**: The kernel parses the map and builds the PMM.
3.  **Paging**: The kernel maps the kernel binary into the virtual address space.
4.  **Interrupts**: GDT/IDT are loaded, enabling hardware interrupts.
5.  **Execution**: Control jumps to the Kaku microkernel `main` function.
