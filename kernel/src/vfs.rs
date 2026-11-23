#![allow(dead_code)]

use alloc::vec::Vec;

#[derive(Clone, Copy)]
pub struct Inode {
    pub id: u64,
    pub permissions: u32,
    pub size: u64,
    pub is_directory: bool,
}

pub struct File {
    pub inode: Inode,
    pub offset: u64,
}

pub enum VfsError {
    NotFound,
    PermissionDenied,
    IoError,
}

pub struct Vfs {
    root_dir: Vec<Inode>,
}

impl Vfs {
    pub fn new() -> Self {
        let mut root_dir = Vec::new();
        root_dir.push(Inode {
            id: 1,
            permissions: 0o755,
            size: 0,
            is_directory: true,
        });
        root_dir.push(Inode {
            id: 2,
            permissions: 0o755,
            size: 0,
            is_directory: true,
        });
        root_dir.push(Inode {
            id: 3,
            permissions: 0o644,
            size: 1024,
            is_directory: false,
        });
        root_dir.push(Inode {
            id: 4,
            permissions: 0o644,
            size: 512,
            is_directory: false,
        });

        Self { root_dir }
    }

    pub fn open(&self, path: &str) -> Result<File, VfsError> {
        if path == "hello.txt" {
            Ok(File {
                inode: Inode {
                    id: 3,
                    permissions: 0o644,
                    size: 1024,
                    is_directory: false,
                },
                offset: 0,
            })
        } else {
            Err(VfsError::NotFound)
        }
    }

    pub fn readdir(&self, _path: &str) -> Result<Vec<Inode>, VfsError> {
        Ok(self.root_dir.clone())
    }

    pub fn read(&self, _file: &File, _buffer: &mut [u8]) -> Result<usize, VfsError> {
        Ok(0)
    }
}
