#![allow(dead_code)]

use crate::ipc::Message;
use alloc::collections::VecDeque;

pub struct MessageQueue {
    queue: VecDeque<Message>,
    capacity: usize,
}

impl MessageQueue {
    pub fn new(capacity: usize) -> Self {
        Self {
            queue: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    pub fn push(&mut self, msg: Message) -> Result<(), &'static str> {
        if self.queue.len() >= self.capacity {
            return Err("queue full");
        }

        self.queue.push_back(msg);
        Ok(())
    }

    pub fn pop(&mut self) -> Option<Message> {
        self.queue.pop_front()
    }
}
