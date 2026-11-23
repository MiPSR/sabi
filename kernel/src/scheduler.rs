#![allow(dead_code)]

use alloc::collections::VecDeque;

pub struct Scheduler {
    pub current_thread: usize,
    ready_queue: VecDeque<usize>,
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            current_thread: 0,
            ready_queue: VecDeque::new(),
        }
    }

    pub fn add_ready_thread(&mut self, thread_id: usize) {
        self.ready_queue.push_back(thread_id);
    }

    pub fn schedule(&mut self) {
        if let Some(next) = self.ready_queue.pop_front() {
            self.current_thread = next;
        }
    }
}
