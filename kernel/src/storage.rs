#![allow(dead_code)]

pub trait BlockDevice: Send + Sync {
    fn read_block(&self, block_id: u64, buffer: &mut [u8]) -> Result<(), StorageError>;
    fn write_block(&self, block_id: u64, buffer: &[u8]) -> Result<(), StorageError>;
    fn block_size(&self) -> usize;
    fn total_blocks(&self) -> u64;
}

#[derive(Debug)]
pub enum StorageError {
    IoError,
    InvalidBlock,
    PermissionDenied,
    Timeout,
}
