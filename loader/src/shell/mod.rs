pub mod programs;

use crate::uefi::{InputKey, SimpleTextOutputProtocol, SystemTable};

const PROMPT: &str = "Sabi> ";
const BANNER: &str = "Sabi Shell\r\nType 'help' for commands.\r\n\r\n";

const KEY_LEFT: u16 = 0x0004;
const KEY_RIGHT: u16 = 0x0003;
const KEY_BACKSPACE: u16 = 0x0008;
const KEY_ENTER: u16 = 0x000d;

pub fn run_shell(system_table: &SystemTable) -> ! {
    let con_in = system_table.con_in;
    let con_out = system_table.con_out;
    let boot_services = system_table.boot_services;

    if con_in.is_null() || con_out.is_null() {
        loop {
            core::hint::spin_loop();
        }
    }

    unsafe {
        ((*con_out).clear_screen)(con_out);
        ((*con_out).enable_cursor)(con_out, true);
    }

    print_banner(con_out);

    let mut line = [0u16; 128];
    let mut len = 0usize;
    let mut cursor_visible = true;
    let mut blink_us = 0usize;
    let mut key = InputKey {
        scan_code: 0,
        unicode_char: 0,
    };

    loop {
        wait_frame(boot_services);
        blink_us = blink_us.saturating_add(16_000);
        if blink_us >= 500_000 {
            blink_us = 0;
            cursor_visible = !cursor_visible;
            unsafe {
                ((*con_out).enable_cursor)(con_out, cursor_visible);
            }
        }

        let status = unsafe { ((*con_in).read_key_stroke)(con_in, &mut key as *mut InputKey) };
        if status == 0 {
            cursor_visible = true;
            unsafe {
                ((*con_out).enable_cursor)(con_out, true);
            }

            match key.unicode_char {
                KEY_BACKSPACE => {
                    if len > 0 {
                        len -= 1;
                        unsafe {
                            print_ascii(con_out, "\x08 \x08");
                        }
                    }
                }
                KEY_ENTER => {
                    unsafe {
                        print_ascii(con_out, "\r\n");
                    }
                    execute_command(system_table, con_out, &line[..len]);
                    len = 0;
                    print_prompt(con_out);
                }
                ch if is_printable(ch) && len < line.len() => {
                    line[len] = ch;
                    len += 1;
                    unsafe {
                        print_unicode(con_out, ch);
                    }
                }
                _ => {
                    let _ = (KEY_LEFT, KEY_RIGHT);
                }
            }
        }
    }
}

fn execute_command(
    system_table: &SystemTable,
    con_out: *mut SimpleTextOutputProtocol,
    line: &[u16],
) {
    if programs::system::help::matches(line) {
        programs::system::help::run(con_out);
    } else if programs::system::clear::matches(line) {
        programs::system::clear::run(con_out);
        print_banner(con_out);
    } else if programs::system::top::matches(line) {
        programs::system::top::run(system_table);
        programs::system::clear::run(con_out);
        print_banner(con_out);
    } else if programs::system::shutdown::matches(line) {
        programs::system::shutdown::run(system_table);
    } else if programs::system::fetch::matches(line) {
        programs::system::fetch::run(system_table);
        programs::system::clear::run(con_out);
        print_banner(con_out);
    } else if programs::games::breakout::matches(line) {
        programs::games::breakout::run(system_table);
        programs::system::clear::run(con_out);
        print_banner(con_out);
    } else if programs::games::tetris::matches(line) {
        programs::games::tetris::run(system_table);
        programs::system::clear::run(con_out);
        print_banner(con_out);
    } else if !line.is_empty() {
        unsafe {
            print_ascii(con_out, "Unknown command\r\n");
        }
    }
}

fn print_banner(con_out: *mut SimpleTextOutputProtocol) {
    unsafe {
        print_ascii(con_out, BANNER);
        print_prompt(con_out);
    }
}

fn print_prompt(con_out: *mut SimpleTextOutputProtocol) {
    unsafe {
        print_ascii(con_out, PROMPT);
    }
}

fn wait_frame(boot_services: *mut crate::uefi::BootServices) {
    if boot_services.is_null() {
        core::hint::spin_loop();
        return;
    }

    unsafe {
        ((*boot_services).stall)(16_000);
    }
}

fn is_printable(ch: u16) -> bool {
    (0x20..=0x7e).contains(&ch)
}

pub(crate) unsafe fn print_ascii(con_out: *mut SimpleTextOutputProtocol, s: &str) {
    let bytes = s.as_bytes();
    let mut buf = [0u16; 256];
    let mut i = 0usize;

    while i < bytes.len() && i + 1 < buf.len() {
        buf[i] = bytes[i] as u16;
        i += 1;
    }
    buf[i] = 0;
    ((*con_out).output_string)(con_out, buf.as_ptr());
}

pub(crate) unsafe fn print_unicode(con_out: *mut SimpleTextOutputProtocol, ch: u16) {
    let buf = [ch, 0];
    ((*con_out).output_string)(con_out, buf.as_ptr());
}
