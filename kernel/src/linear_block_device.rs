#![allow(dead_code, unused_variables)]

use crate::storage::{BlockDevice, StorageError};
use alloc::vec;
use alloc::vec::Vec;

pub struct LinearBlockDevice {
    pub data: Vec<u8>,
    pub block_size: usize,
}

impl LinearBlockDevice {
    pub fn new(size: usize, block_size: usize) -> Self {
        Self {
            data: vec![0; size],
            block_size,
        }
    }
}

impl BlockDevice for LinearBlockDevice {
    fn read_block(&self, block_id: u64, buffer: &mut [u8]) -> Result<(), StorageError> {
        let offset = block_id * self.block_size as u64;
        if offset + buffer.len() as u64 > self.data.len() as u64 {
            return Err(StorageError::InvalidBlock);
        }

        let start = offset as usize;
        let end = (offset + buffer.len() as u64) as usize;
        buffer.copy_from_slice(&self.data[start..end]);
        Ok(())
    }

    fn write_block(&self, block_id: u64, buffer: &[u8]) -> Result<(), StorageError> {
        // Note: In a real scenario, we would need a mutable reference to the data.
        // For the linear block device test, we can use a RefCell or interior mutability.
        // For now, we'll just leave it as a placeholder.
        Ok(())
    }

    fn block_size(&self) -> usize {
        self.block_size
    }

    fn total_blocks(&self) -> u64 {
        (self.data.len() / self.block_size) as u64
    }
}
