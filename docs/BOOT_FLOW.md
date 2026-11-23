# Boot Flow

1. UEFI loads the Rust UEFI application.
2. Loader initializes minimal CPU state and parses the memory map.
3. Loader prepares the PMM, paging scaffolds, and kernel handover data.
4. Loader transfers control to the kernel entry point.
5. Kernel initializes allocator, logging, initrd, terminal, and hardening hooks.
6. User-space starts from the shell and editor scaffolds.
