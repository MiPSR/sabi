#![allow(dead_code)]

pub struct PerfSample {
    pub name: &'static str,
    pub start_cycles: u64,
    pub end_cycles: u64,
}

impl PerfSample {
    pub fn new(name: &'static str, start_cycles: u64, end_cycles: u64) -> Self {
        Self {
            name,
            start_cycles,
            end_cycles,
        }
    }

    pub fn cycles(&self) -> u64 {
        self.end_cycles.saturating_sub(self.start_cycles)
    }
}

pub fn record_sample(_sample: PerfSample) {
    // Placeholder: future aggregation will feed the release profiling report.
}
