# Final Release Candidate Build

## Scope
- Build the loader, kernel, and userland workspace members in release mode.
- Keep the build reproducible and Rust-only.
- Verify the final image path under QEMU/OVMF where available.

## Build Steps
1. Run formatting and workspace checks.
2. Build the workspace in release mode.
3. Capture the resulting artifacts for boot-time validation.

## Acceptance
- No compilation errors.
- No new warnings introduced in release-targeted code paths.
- Boot path remains unchanged from the verified development build.
