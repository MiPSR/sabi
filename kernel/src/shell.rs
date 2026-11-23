#![allow(dead_code)]

use alloc::string::{String, ToString};

pub struct Shell {
    pub prompt: String,
}

impl Shell {
    pub fn new() -> Self {
        Self {
            prompt: "> ".to_string(),
        }
    }

    pub fn run(&mut self) {
        loop {
            // Read input from stdin
            // Parse command
            // Execute command
            // Print output
        }
    }
}
