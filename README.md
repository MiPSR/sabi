# Sabi OS

Sabi is a pure Rust, POSIX-compliant microkernel operating system built on the **Kaku** microkernel architecture.

## Philosophy
- **Rust-First**: Leveraging Rust's safety and performance for a clean-room implementation.
- **Kaku Architecture**: A microkernel approach focusing on message passing and modularity.
- **POSIX Compliance**: Providing a familiar environment for userspace applications.
- **Integrity**: Strict isolation between kernel and drivers/userspace.

## License
Sabi is licensed under the **GNU AGPLv3**. All code must be open-source. Proprietary code is strictly prohibited.

## Prerequisites
- Nix package manager
- QEMU
- OVMF (Open Virtual Machine Firmware)
- Rust toolchain (via Nix)

## Build Instructions
1. Enter the shell: `nix-shell`
2. Build the loader: `cargo build -p loader`
3. Build the kernel: `cargo build -p kernel`

## Documentation
See `docs/INDEX.md` for the full documentation map.
