#![allow(dead_code)]

use alloc::vec::Vec;

pub struct Ext4Inode {
    pub inode_id: u64,
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub size: u64,
    pub atime: u64,
    pub mtime: u64,
    pub ctime: u64,
    pub links_count: u32,
    pub extents: Vec<Extent>,
}

pub struct Extent {
    pub block_number: u64,
    pub length: u32,
    pub generation: u32,
}

impl Ext4Inode {
    pub fn new(id: u64) -> Self {
        Self {
            inode_id: id,
            mode: 0o644,
            uid: 0,
            gid: 0,
            size: 0,
            atime: 0,
            mtime: 0,
            ctime: 0,
            links_count: 1,
            extents: Vec::new(),
        }
    }

    pub fn add_extent(&mut self, block_number: u64, length: u32) {
        self.extents.push(Extent {
            block_number,
            length,
            generation: 0,
        });
    }
}
