#![allow(dead_code)]

pub enum SyscallNumber {
    Exit = 0,
    Fork = 1,
    Exec = 2,
    Brk = 3,
    Mmap = 4,
    Read = 5,
    Readdir = 6,
    Pipe = 7,
}

pub struct SyscallDispatcher;

impl SyscallDispatcher {
    pub fn dispatch(number: usize, args: [usize; 6]) -> usize {
        let _ = args;
        match number {
            0 => {
                // Exit
                0
            }
            1 => {
                // Fork
                usize::MAX
            }
            2 => {
                // Exec
                usize::MAX
            }
            3 => {
                // Brk
                usize::MAX
            }
            4 => {
                // Mmap
                usize::MAX
            }
            5 => {
                // Read
                usize::MAX
            }
            6 => {
                // Readdir
                usize::MAX
            }
            7 => {
                // Pipe
                usize::MAX
            }
            _ => usize::MAX,
        }
    }
}
