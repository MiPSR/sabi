#![allow(dead_code)]

use crate::message_queue::MessageQueue;

pub enum MessageType {
    Data,
    Signal,
    Request,
    Response,
}

#[repr(C)]
pub struct MessageHeader {
    pub msg_type: MessageType,
    pub sender_id: u32,
    pub receiver_id: u32,
    pub payload_len: usize,
}

#[repr(C)]
pub struct Message {
    pub header: MessageHeader,
    pub payload: [u8; 256],
}

pub struct MpcPort {
    queue: MessageQueue,
}

impl MpcPort {
    pub fn new(capacity: usize) -> Self {
        Self {
            queue: MessageQueue::new(capacity),
        }
    }

    pub fn send(&mut self, msg: Message) -> Result<(), &'static str> {
        self.queue.push(msg)
    }

    pub fn receive(&mut self) -> Option<Message> {
        self.queue.pop()
    }
}
