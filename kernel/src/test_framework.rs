#![allow(dead_code)]

use alloc::string::String;
use alloc::vec::Vec;

pub enum TestResult {
    Passed,
    Failed(String),
    Error(String),
}

pub struct TestCase {
    pub name: &'static str,
    pub test_func: fn() -> TestResult,
}

pub struct TestRunner {
    pub tests: Vec<TestCase>,
}

impl TestRunner {
    pub fn new() -> Self {
        Self { tests: Vec::new() }
    }

    pub fn add_test(&mut self, name: &'static str, test_func: fn() -> TestResult) {
        self.tests.push(TestCase { name, test_func });
    }

    pub fn run_all(&self) {
        let mut passed = 0;
        let mut failed = 0;

        for test in &self.tests {
            match (test.test_func)() {
                TestResult::Passed => {
                    // In a real implementation, this would print to the terminal
                    passed += 1;
                }
                TestResult::Failed(_err) => {
                    failed += 1;
                }
                TestResult::Error(_err) => {
                    failed += 1;
                }
            }
        }
        let _summary = (passed, failed);
    }
}
