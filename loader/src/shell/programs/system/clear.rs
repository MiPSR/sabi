use crate::uefi::SimpleTextOutputProtocol;

pub fn matches(line: &[u16]) -> bool {
    eq_ascii(line, b"clear")
}

pub fn run(con_out: *mut SimpleTextOutputProtocol) {
    unsafe {
        ((*con_out).clear_screen)(con_out);
    }
}

fn eq_ascii(line: &[u16], expected: &[u8]) -> bool {
    line.len() == expected.len()
        && line
            .iter()
            .zip(expected.iter())
            .all(|(actual, wanted)| *actual == *wanted as u16)
}
