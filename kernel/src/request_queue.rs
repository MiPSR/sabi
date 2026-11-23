#![allow(dead_code)]

use alloc::collections::VecDeque;

pub enum RequestStatus {
    Queued,
    Processing,
    Completed,
    Failed(u32),
}

pub struct BlockRequest {
    pub block_id: u64,
    pub buffer: *mut u8,
    pub length: usize,
    pub status: RequestStatus,
    pub callback: extern "C" fn(*mut BlockRequest),
}

pub struct RequestQueue {
    pub requests: VecDeque<*mut BlockRequest>,
    pub max_size: usize,
}

impl RequestQueue {
    pub fn new(max_size: usize) -> Self {
        Self {
            requests: VecDeque::with_capacity(max_size),
            max_size,
        }
    }

    pub fn push(&mut self, request: *mut BlockRequest) -> Result<(), &'static str> {
        if self.requests.len() < self.max_size {
            self.requests.push_back(request);
            Ok(())
        } else {
            Err("Queue Full")
        }
    }

    pub fn pop(&mut self) -> Option<*mut BlockRequest> {
        self.requests.pop_front()
    }
}
