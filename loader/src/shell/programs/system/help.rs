use crate::shell::print_ascii;
use crate::uefi::SimpleTextOutputProtocol;

pub fn matches(line: &[u16]) -> bool {
    eq_ascii(line, b"help")
}

pub fn run(con_out: *mut SimpleTextOutputProtocol) {
    unsafe {
        print_ascii(
            con_out,
            "Commands: help clear top shutdown halt breakout tetris game fetch fastfetch neofetch\r\n",
        );
    }
}

fn eq_ascii(line: &[u16], expected: &[u8]) -> bool {
    line.len() == expected.len()
        && line
            .iter()
            .zip(expected.iter())
            .all(|(actual, wanted)| *actual == *wanted as u16)
}
