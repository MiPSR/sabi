# Phase 9: Production Refinement Development Plan

## 1. Intermediate Goals (Sprint Roadmap)

*   **Sprint 1: Kernel Hardening**
    *   Audit privileged transitions and exception handlers.
    *   Define KPTI-compatible kernel/user memory separation.
    *   Add SMEP/SMAP readiness checks and boot-time gating.

*   **Sprint 2: Performance Optimizations**
    *   Reduce allocator and scheduler overhead hotspots.
    *   Tighten IPC queue and VFS metadata paths.
    *   Review cache-line alignment for shared kernel data.

*   **Sprint 3: Full Documentation**
    *   Consolidate subsystem docs into a release-oriented index.
    *   Document boot flow, userland startup, and filesystem assumptions.
    *   Add module-level invariants and unsafe-code notes.

*   **Sprint 4: Release Candidate Build**
    *   Freeze kernel/userland ABI surfaces.
    *   Add reproducible build metadata and release tags.
    *   Perform final smoke tests under QEMU/OVMF.

## 2. Technical Requirements

### Hardening
- Keep the kernel clean-room and Rust-only.
- Gate CPU features on explicit detection and safe fallback.

### Release Discipline
- Treat warnings as regressions for release builds.
- Require a verified bootable image before tagging a candidate.

## 3. Integration Plan

1.  **Security Pass**: Hardening and privilege boundary review.
2.  **Optimization Pass**: Profile and trim hot paths.
3.  **Documentation Pass**: Lock down the public architecture story.
4.  **Release Pass**: Build and validate the final bootable image.
