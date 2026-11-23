#![allow(dead_code)]

use alloc::collections::VecDeque;

pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

pub struct LogEntry {
    pub level: LogLevel,
    pub timestamp: u64,
    pub module: &'static str,
    pub message: &'static str,
}

pub struct Logger {
    buffer: VecDeque<LogEntry>,
    max_buffer_size: usize,
}

impl Logger {
    pub fn new(max_buffer_size: usize) -> Self {
        Self {
            buffer: VecDeque::with_capacity(max_buffer_size),
            max_buffer_size,
        }
    }

    pub fn log(&mut self, level: LogLevel, module: &'static str, message: &'static str) {
        if self.buffer.len() >= self.max_buffer_size {
            self.buffer.pop_front();
        }

        self.buffer.push_back(LogEntry {
            level,
            timestamp: 0,
            module,
            message,
        });
    }
}

pub static mut GLOBAL_LOGGER: Option<Logger> = None;

pub fn init_logger(max_buffer_size: usize) {
    unsafe {
        GLOBAL_LOGGER = Some(Logger::new(max_buffer_size));
    }
}

pub fn log(level: LogLevel, module: &'static str, message: &'static str) {
    unsafe {
        if let Some(ref mut logger) = GLOBAL_LOGGER {
            logger.log(level, module, message);
        }
    }
}
