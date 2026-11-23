use crate::uefi::{ResetType, SystemTable};

pub fn matches(line: &[u16]) -> bool {
    eq_ascii(line, b"shutdown") || eq_ascii(line, b"halt")
}

pub fn run(system_table: &SystemTable) -> ! {
    if system_table.runtime_services.is_null() {
        loop {
            core::hint::spin_loop();
        }
    }

    unsafe {
        ((*system_table.runtime_services).reset_system)(
            ResetType::Shutdown,
            0,
            0,
            core::ptr::null(),
        );
    }

    loop {
        core::hint::spin_loop();
    }
}

fn eq_ascii(line: &[u16], expected: &[u8]) -> bool {
    line.len() == expected.len()
        && line
            .iter()
            .zip(expected.iter())
            .all(|(actual, wanted)| *actual == *wanted as u16)
}
