use crate::shell::print_ascii;
use crate::shell::programs::games::breakout::renderer::Renderer;
use crate::uefi::{SimpleTextOutputProtocol, SystemTable};

pub fn matches(line: &[u16]) -> bool {
    eq_ascii(line, b"fetch") || eq_ascii(line, b"fastfetch") || eq_ascii(line, b"neofetch")
}

pub fn run(system_table: &SystemTable) {
    let con_out = system_table.con_out;
    if con_out.is_null() {
        return;
    }

    let mut renderer = match unsafe { Renderer::new(system_table) } {
        Some(r) => r,
        None => {
            unsafe {
                ((*con_out).clear_screen)(con_out);
                print_ascii(con_out, "Sabi\r\n(no graphics output)\r\n");
            }
            return;
        }
    };

    let logo = Mascot::new();

    unsafe {
        renderer.clear(renderer.color(12, 16, 28));
        renderer.draw_border(renderer.color(36, 52, 88));
        logo.draw(&mut renderer, 24, 28, 12);
        renderer.present();

        ((*con_out).clear_screen)(con_out);
        set_pos(con_out, 0, 0);
        print_ascii(con_out, "Sabi\r\n");
        set_pos(con_out, 0, 2);
        print_ascii(con_out, "host        sabi-uefi\r\n");
        print_ascii(con_out, "kernel      no_std shell\r\n");
        print_ascii(con_out, "ui          framebuffer + text\r\n");
        print_ascii(con_out, "shell       breakout / top / fetch\r\n");
        print_ascii(con_out, "theme       glasses + halo mascot\r\n");
        print_ascii(con_out, "\r\npress any key to return\r\n");
    }

    wait_for_key(system_table.con_in, con_out);
}

fn wait_for_key(
    con_in: *mut crate::uefi::SimpleTextInputProtocol,
    con_out: *mut SimpleTextOutputProtocol,
) {
    let mut key = crate::uefi::InputKey {
        scan_code: 0,
        unicode_char: 0,
    };
    loop {
        let status = unsafe { ((*con_in).read_key_stroke)(con_in, &mut key as *mut _) };
        if status == 0 {
            unsafe {
                ((*con_out).enable_cursor)(con_out, true);
            }
            return;
        }
        core::hint::spin_loop();
    }
}

unsafe fn set_pos(con_out: *mut SimpleTextOutputProtocol, col: usize, row: usize) {
    ((*con_out).set_cursor_position)(con_out, col, row);
}

fn eq_ascii(line: &[u16], expected: &[u8]) -> bool {
    line.len() == expected.len()
        && line
            .iter()
            .zip(expected.iter())
            .all(|(actual, wanted)| *actual == *wanted as u16)
}

struct Mascot;

impl Mascot {
    const ART: [&'static str; 24] = [
        ".......*****.......*****",
        "......*#####*.....*#####*",
        ".....*##...##*...*##...##*",
        "....*##..g..##*.*##..g..##",
        "....*##.gggg.##*##.gggg.##",
        "....*##.#oo#..#.#..#oo#.##",
        "....*##.#oo#..#.#..#oo#.##",
        ".....*##..##..###..##..##*",
        "......*###..#######..###*",
        ".......*##..#######..##*",
        ".......*##..#######..##*",
        "........*#..#######..#*",
        "........*#..##...##..#*",
        ".......*##..##...##..##*",
        "......*###..###.###..###*",
        ".....*###....#####....###*",
        "....*###....#######....###*",
        "...*###.....#######.....###*",
        "..*###......#######......###*",
        ".*###.......#######.......###*",
        "*###........#######........###*",
        "*##..........#####..........##*",
        ".*............###............*.",
        "..............###..............",
    ];

    fn new() -> Self {
        Self
    }

    fn draw(&self, renderer: &mut Renderer, x: i32, y: i32, scale: i32) {
        for (row, line) in Self::ART.iter().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                let color = match ch {
                    '*' => renderer.color(244, 214, 92),
                    '#' => renderer.color(24, 24, 40),
                    '.' => renderer.color(242, 206, 180),
                    'g' => renderer.color(18, 18, 28),
                    'o' => renderer.color(250, 250, 250),
                    _ => continue,
                };
                unsafe {
                    renderer.fill_rect(
                        x + (col as i32) * scale,
                        y + (row as i32) * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }

        unsafe {
            renderer.fill_rect(
                x + 52 * scale / 2,
                y + 3 * scale,
                scale * 2,
                scale * 2,
                renderer.color(245, 245, 250),
            );
            renderer.fill_rect(
                x + 55 * scale / 2,
                y + 3 * scale,
                scale * 2,
                scale * 2,
                renderer.color(245, 245, 250),
            );
            renderer.fill_rect(
                x + 57 * scale / 2,
                y + 5 * scale,
                scale,
                scale,
                renderer.color(40, 80, 190),
            );
            renderer.fill_rect(
                x + 63 * scale / 2,
                y + 5 * scale,
                scale,
                scale,
                renderer.color(40, 80, 190),
            );
        }
    }
}
