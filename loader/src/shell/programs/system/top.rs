use crate::shell::print_ascii;
use crate::uefi::{InputKey, SimpleTextOutputProtocol, SystemTable};

const KEY_Q: u16 = b'q' as u16;
const KEY_Q_UPPER: u16 = b'Q' as u16;

pub fn matches(line: &[u16]) -> bool {
    eq_ascii(line, b"top")
}

pub fn run(system_table: &SystemTable) {
    let con_in = system_table.con_in;
    let con_out = system_table.con_out;
    let boot_services = system_table.boot_services;

    if con_in.is_null() || con_out.is_null() {
        return;
    }

    unsafe {
        ((*con_out).clear_screen)(con_out);
        ((*con_out).enable_cursor)(con_out, false);
    }

    let mut key = InputKey {
        scan_code: 0,
        unicode_char: 0,
    };
    let mut tick = 0u32;

    loop {
        tick = tick.wrapping_add(1);
        let cpu = ((tick / 2) % 100) as usize;
        let mem = 38usize;

        unsafe {
            ((*con_out).clear_screen)(con_out);
            print_ascii(con_out, "Sabi Top\r\n\r\n");
            print_ascii(con_out, "CPU  [");
            print_bar(con_out, cpu, 30);
            print_ascii(con_out, "] ");
            print_percent(con_out, cpu as u32);
            print_ascii(con_out, "\r\n");

            print_ascii(con_out, "MEM  [");
            print_bar(con_out, mem, 30);
            print_ascii(con_out, "] ");
            print_percent(con_out, mem as u32);
            print_ascii(con_out, "\r\n\r\n");

            print_ascii(con_out, "Tasks\r\n");
            print_ascii(con_out, "- shell\r\n");
            print_ascii(con_out, "- breakout\r\n");
            print_ascii(con_out, "- fetch\r\n");
            print_ascii(con_out, "\r\nPress q to return\r\n");
        }

        let status = unsafe { ((*con_in).read_key_stroke)(con_in, &mut key as *mut InputKey) };
        if status == 0 && (key.unicode_char == KEY_Q || key.unicode_char == KEY_Q_UPPER) {
            unsafe {
                ((*con_out).enable_cursor)(con_out, true);
            }
            return;
        }

        wait_frame(boot_services);
    }
}

fn print_bar(con_out: *mut SimpleTextOutputProtocol, filled_percent: usize, width: usize) {
    let filled = filled_percent.min(100) * width / 100;
    let mut buf = [0u16; 64];
    let mut i = 0usize;
    while i < width && i < buf.len() {
        buf[i] = if i < filled { b'#' as u16 } else { b'.' as u16 };
        i += 1;
    }
    buf[i] = 0;
    unsafe {
        ((*con_out).output_string)(con_out, buf.as_ptr());
    }
}

fn print_percent(con_out: *mut SimpleTextOutputProtocol, value: u32) {
    let tens = (value / 10) as u8;
    let ones = (value % 10) as u8;
    let buf = [
        b'0' as u16 + tens as u16,
        b'0' as u16 + ones as u16,
        b'%' as u16,
        0,
    ];
    unsafe {
        ((*con_out).output_string)(con_out, buf.as_ptr());
    }
}

fn wait_frame(boot_services: *mut crate::uefi::BootServices) {
    if boot_services.is_null() {
        core::hint::spin_loop();
        return;
    }

    unsafe {
        ((*boot_services).stall)(125_000);
    }
}

fn eq_ascii(line: &[u16], expected: &[u8]) -> bool {
    line.len() == expected.len()
        && line
            .iter()
            .zip(expected.iter())
            .all(|(actual, wanted)| *actual == *wanted as u16)
}
