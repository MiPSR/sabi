# Phase 6: Filesystem (ext4) Development Plan

## 1. Intermediate Goals (Sprint Roadmap)

*   **Sprint 1: Block Device Layer**
    *   Define the `BlockDevice` trait for abstracting storage.
    *   Implement a `VirtIO-Block` driver for QEMU.
    *   Implement a `LinearBlockDevice` for in-memory testing.

*   **Sprint 2: Block Driver & Request Queue**
    *   Implement a request queue to handle asynchronous I/O.
    *   Implement a request scheduler (Deadline or BFQ-lite).
    *   Develop the DMA mapping layer.

*   **Sprint 3: Ext4 Superblock & Group Descriptors**
    *   Implement the `ext4_super_block` structure.
    *   Implement group descriptor management.
    *   Develop the block bitmap and inode bitmap allocation.

*   **Sprint 4: Inode Management & Extents**
    *   Implement `ext4_inode` structures.
    *   Implement the extent tree for block mapping.
    *   Implement directory entry (`ext4_dir_entry`) handling.

*   **Sprint 5: Journaling System**
    *   Implement the JBD2-lite journaling system.
    *   Support atomic metadata updates.
    *   Implement the "checkpoint" mechanism.

## 2. Technical Requirements

### Block Layer Architecture
- The filesystem must operate on logical blocks.
- The Block Layer will provide a unified interface for the VFS to request blocks.

### Ext4 Specifics
- Support for 4KB blocks.
- Use of `extents` for efficient large file storage.
- Thread-safe access to the journal and bitmaps.

## 3. Integration Plan

1.  **Block Layer**: Provides the foundation for all disk-based filesystems.
2.  **VFS**: Connects to the Block Layer via the `ext4_file_operations` table.
3.  **Driver**: Provides the physical path to the data (VirtIO/SATA).
4.  **Journaling**: Ensures filesystem consistency during crashes.
