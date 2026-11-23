#![allow(dead_code)]

use alloc::collections::VecDeque;
use alloc::vec::Vec;

pub struct JournalTransaction {
    pub block_id: u64,
    pub data: Vec<u8>,
    pub is_commit: bool,
}

pub struct Jbd2Lite {
    pub transaction_buffer: VecDeque<JournalTransaction>,
    pub journal_block_id: u64,
}

impl Jbd2Lite {
    pub fn new(journal_block_id: u64) -> Self {
        Self {
            transaction_buffer: VecDeque::new(),
            journal_block_id,
        }
    }

    pub fn add_transaction(&mut self, block_id: u64, data: Vec<u8>, is_commit: bool) {
        let tx = JournalTransaction {
            block_id,
            data,
            is_commit,
        };
        self.transaction_buffer.push_back(tx);
    }

    pub fn commit_journal(&mut self) {
        // Placeholder for committing the journal to disk
        self.transaction_buffer.clear();
    }
}
