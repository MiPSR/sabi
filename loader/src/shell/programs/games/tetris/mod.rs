use crate::shell::programs::games::breakout::renderer::Renderer;
use crate::uefi::{InputKey, SimpleTextInputProtocol, SystemTable};

const BOARD_W: i32 = 10;
const BOARD_H: i32 = 20;
const CELL: i32 = 24;
const FRAME_DELAY_US: usize = 8_000;
const DROP_FRAMES: u32 = 18;

pub fn matches(line: &[u16]) -> bool {
    eq_ascii(line, b"tetris")
}

pub fn run(system_table: &SystemTable) {
    let mut renderer = match unsafe { Renderer::new(system_table) } {
        Some(r) => r,
        None => return,
    };

    let con_in = system_table.con_in;
    if con_in.is_null() {
        return;
    }

    let mut board = Board::new();
    let mut bag = Bag::new(0x7a11_5d1u32);
    let mut piece = bag.next();
    let mut next_piece = bag.next();
    let mut key = InputKey {
        scan_code: 0,
        unicode_char: 0,
    };
    let mut frame = 0u32;
    let mut score = 0u32;
    let mut lines = 0u32;
    let mut level = 1u32;

    unsafe {
        renderer.clear(renderer.color(10, 12, 20));
    }

    loop {
        if !poll_key(con_in, &mut key, &board, &mut piece) {
            return;
        }

        frame = frame.wrapping_add(1);
        if frame % DROP_FRAMES == 0 {
            if !try_move(&board, &mut piece, 0, 1) {
                lock_piece(&mut board, &piece);
                let cleared = board.clear_lines();
                if cleared > 0 {
                    lines += cleared as u32;
                    score += match cleared {
                        1 => 100,
                        2 => 300,
                        3 => 500,
                        _ => 800,
                    } * level;
                    level = 1 + lines / 10;
                }
                piece = next_piece;
                next_piece = bag.next();
                if !board.can_place(&piece) {
                    draw_game_over(&mut renderer, &board, score, lines, level);
                    wait_for_quit(con_in);
                    return;
                }
            }
        }

        render(&mut renderer, &board, &piece, score, lines, level);
        unsafe {
            renderer.present();
        }
        wait_frame(system_table.boot_services);
    }
}

fn render(
    renderer: &mut Renderer,
    board: &Board,
    piece: &Piece,
    score: u32,
    lines: u32,
    level: u32,
) {
    let frame_x = ((renderer.width as i32) - BOARD_W * CELL) / 2 - 20;
    let frame_y = ((renderer.height as i32) - BOARD_H * CELL) / 2 - 20;
    let board_x = frame_x + 20;
    let board_y = frame_y + 20;

    unsafe {
        renderer.clear(renderer.color(8, 12, 22));
        renderer.draw_border(renderer.color(38, 54, 92));
        renderer.fill_rect(
            frame_x,
            frame_y,
            BOARD_W * CELL + 40,
            BOARD_H * CELL + 40,
            renderer.color(16, 22, 38),
        );
        renderer.fill_rect(
            board_x,
            board_y,
            BOARD_W * CELL,
            BOARD_H * CELL,
            renderer.color(22, 28, 46),
        );
    }

    board.draw(renderer, board_x, board_y);
    draw_piece(renderer, piece, board_x, board_y);
    draw_hud(
        renderer,
        score,
        lines,
        level,
        frame_x + BOARD_W * CELL + 60,
        frame_y + 40,
    );
}

fn draw_game_over(renderer: &mut Renderer, board: &Board, score: u32, lines: u32, level: u32) {
    unsafe {
        renderer.clear(renderer.color(12, 8, 16));
        renderer.draw_border(renderer.color(150, 34, 60));
    }
    board.draw(renderer, 60, 40);
    draw_hud(renderer, score, lines, level, 60, 20);
}

fn draw_hud(renderer: &mut Renderer, score: u32, lines: u32, level: u32, x: i32, y: i32) {
    let panel_w = 180;
    let panel_h = 150;
    unsafe {
        renderer.fill_rect(x, y, panel_w, panel_h, renderer.color(14, 18, 30));
        renderer.fill_rect(x, y, panel_w, 4, renderer.color(120, 170, 255));
        renderer.fill_rect(x, y, 4, panel_h, renderer.color(120, 170, 255));
        renderer.fill_rect(
            x + panel_w - 4,
            y,
            4,
            panel_h,
            renderer.color(120, 170, 255),
        );
        renderer.fill_rect(
            x,
            y + panel_h - 4,
            panel_w,
            4,
            renderer.color(120, 170, 255),
        );
    }

    let mascot = Mascot::new();
    mascot.draw(renderer, x + 18, y + 10, 3);

    draw_text(
        renderer,
        x + 12,
        y + 104,
        &[("score", score), ("lines", lines), ("level", level)],
    );
}

fn draw_text(renderer: &mut Renderer, x: i32, y: i32, items: &[(&str, u32)]) {
    let mut yy = y;
    for (label, value) in items {
        draw_label_value(renderer, x, yy, label, *value);
        yy += 18;
    }
}

fn draw_label_value(renderer: &mut Renderer, x: i32, y: i32, label: &str, value: u32) {
    let color = renderer.color(230, 232, 244);
    draw_string(renderer, x, y, label, color);
    draw_string(renderer, x + 70, y, ":", color);
    draw_number(renderer, x + 88, y, value, color);
}

fn draw_piece(renderer: &mut Renderer, piece: &Piece, board_x: i32, board_y: i32) {
    let color = piece_color(piece.kind);
    for (x, y) in piece.blocks() {
        if y >= 0 {
            unsafe {
                renderer.fill_rect(
                    board_x + x * CELL + 1,
                    board_y + y * CELL + 1,
                    CELL - 2,
                    CELL - 2,
                    color,
                );
            }
        }
    }
}

fn draw_string(renderer: &mut Renderer, x: i32, y: i32, s: &str, color: u32) {
    let mut cx = x;
    for ch in s.chars() {
        draw_glyph(renderer, cx, y, ch, color);
        cx += 8;
    }
}

fn draw_number(renderer: &mut Renderer, x: i32, y: i32, value: u32, color: u32) {
    let mut buf = [0u8; 10];
    let mut n = value;
    let mut len = 0usize;
    if n == 0 {
        buf[0] = b'0';
        len = 1;
    } else {
        while n > 0 && len < buf.len() {
            buf[len] = b'0' + (n % 10) as u8;
            n /= 10;
            len += 1;
        }
    }

    for i in 0..len {
        draw_glyph(
            renderer,
            x + (i as i32) * 8,
            y,
            buf[len - 1 - i] as char,
            color,
        );
    }
}

fn draw_glyph(renderer: &mut Renderer, x: i32, y: i32, ch: char, color: u32) {
    let bits = glyph_bits(ch);
    for row in 0..7 {
        for col in 0..5 {
            if (bits[row] >> (4 - col)) & 1 == 1 {
                unsafe {
                    renderer.fill_rect(x + col as i32, y + row as i32, 1, 1, color);
                }
            }
        }
    }
}

fn glyph_bits(ch: char) -> [u8; 7] {
    match ch {
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b00001, 0b00001, 0b11110,
        ],
        '6' => [
            0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b11100,
        ],
        's' | 'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'c' | 'C' => [
            0b00111, 0b01000, 0b10000, 0b10000, 0b10000, 0b01000, 0b00111,
        ],
        'o' | 'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'r' | 'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'e' | 'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'l' | 'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'v' | 'V' => [
            0b10001, 0b10001, 0b10001, 0b01010, 0b01010, 0b00100, 0b00100,
        ],
        'n' | 'N' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001,
        ],
        ':' => [
            0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000,
        ],
        ' ' => [0; 7],
        _ => [0; 7],
    }
}

fn piece_color(kind: usize) -> u32 {
    match kind {
        0 => 0x00F0F060,
        1 => 0x0000D0F0,
        2 => 0x00A040F0,
        3 => 0x00F08040,
        4 => 0x00F04040,
        5 => 0x0040D060,
        _ => 0x00D070F0,
    }
}

fn wait_frame(boot_services: *mut crate::uefi::BootServices) {
    if boot_services.is_null() {
        core::hint::spin_loop();
        return;
    }

    unsafe {
        ((*boot_services).stall)(FRAME_DELAY_US);
    }
}

fn wait_for_quit(con_in: *mut SimpleTextInputProtocol) {
    let mut key = InputKey {
        scan_code: 0,
        unicode_char: 0,
    };
    loop {
        let status = unsafe { ((*con_in).read_key_stroke)(con_in, &mut key as *mut InputKey) };
        if status == 0 && (key.unicode_char == b'q' as u16 || key.unicode_char == b'Q' as u16) {
            break;
        }
        core::hint::spin_loop();
    }
}

fn poll_key(
    con_in: *mut SimpleTextInputProtocol,
    key: &mut InputKey,
    board: &Board,
    piece: &mut Piece,
) -> bool {
    let status = unsafe { ((*con_in).read_key_stroke)(con_in, key as *mut InputKey) };
    if status != 0 {
        return true;
    }

    const KEY_LEFT: u16 = b'a' as u16;
    const KEY_RIGHT: u16 = b'd' as u16;
    const KEY_ROTATE: u16 = b'w' as u16;
    const KEY_DOWN: u16 = b's' as u16;
    const KEY_DROP: u16 = b' ' as u16;
    const KEY_QUIT: u16 = b'q' as u16;

    match key.unicode_char {
        KEY_LEFT => {
            let _ = try_move_global(board, piece, -1, 0);
        }
        KEY_RIGHT => {
            let _ = try_move_global(board, piece, 1, 0);
        }
        KEY_ROTATE => {
            try_rotate(board, piece);
        }
        KEY_DOWN => {
            let _ = try_move_global(board, piece, 0, 1);
        }
        KEY_DROP => while try_move_global(board, piece, 0, 1) {},
        KEY_QUIT => return false,
        _ => {}
    }

    true
}

fn try_move_global(board: &Board, piece: &mut Piece, dx: i32, dy: i32) -> bool {
    let old_x = piece.x;
    let old_y = piece.y;
    piece.x += dx;
    piece.y += dy;
    if board.can_place(piece) {
        true
    } else {
        piece.x = old_x;
        piece.y = old_y;
        false
    }
}

fn try_rotate(board: &Board, piece: &mut Piece) -> bool {
    let old = *piece;
    piece.rot = (piece.rot + 1) % 4;

    const KICKS: &[(i32, i32)] = &[
        (0, 0),
        (-1, 0),
        (1, 0),
        (-2, 0),
        (2, 0),
        (0, -1),
        (-1, -1),
        (1, -1),
    ];

    for (dx, dy) in KICKS {
        piece.x = old.x + dx;
        piece.y = old.y + dy;
        if board.can_place(piece) {
            return true;
        }
    }

    *piece = old;
    false
}

fn lock_piece(board: &mut Board, piece: &Piece) {
    for (x, y) in piece.blocks() {
        if y >= 0 && y < BOARD_H && x >= 0 && x < BOARD_W {
            board.cells[y as usize][x as usize] = piece.kind as u8 + 1;
        }
    }
}

fn try_move(board: &Board, piece: &mut Piece, dx: i32, dy: i32) -> bool {
    let old = *piece;
    piece.x += dx;
    piece.y += dy;
    if board.can_place(piece) {
        true
    } else {
        *piece = old;
        false
    }
}

#[derive(Clone, Copy)]
struct Piece {
    kind: usize,
    rot: u8,
    x: i32,
    y: i32,
}

impl Piece {
    fn new(kind: usize) -> Self {
        Self {
            kind,
            rot: 0,
            x: 3,
            y: 0,
        }
    }

    fn blocks(&self) -> [(i32, i32); 4] {
        let base = BASE_PIECES[self.kind];
        let mut out = [(0, 0); 4];
        let mut i = 0;
        while i < 4 {
            let (mut x, mut y) = base[i];
            let mut r = 0;
            while r < self.rot {
                let rx = y;
                let ry = 3 - x;
                x = rx;
                y = ry;
                r += 1;
            }
            out[i] = (self.x + x, self.y + y);
            i += 1;
        }
        out
    }
}

struct Bag {
    seed: u32,
    pieces: [usize; 7],
    index: usize,
}

impl Bag {
    fn new(seed: u32) -> Self {
        let mut bag = Self {
            seed,
            pieces: [0, 1, 2, 3, 4, 5, 6],
            index: 7,
        };
        bag.refill();
        bag
    }

    fn next(&mut self) -> Piece {
        if self.index >= self.pieces.len() {
            self.refill();
        }

        let kind = self.pieces[self.index];
        self.index += 1;
        Piece::new(kind)
    }

    fn refill(&mut self) {
        self.index = 0;
        self.pieces = [0, 1, 2, 3, 4, 5, 6];

        for i in (1..self.pieces.len()).rev() {
            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let j = (self.seed as usize) % (i + 1);
            self.pieces.swap(i, j);
        }
    }
}

const BASE_PIECES: [[(i32, i32); 4]; 7] = [
    [(0, 1), (1, 1), (2, 1), (3, 1)],
    [(1, 0), (1, 1), (1, 2), (1, 3)],
    [(1, 0), (0, 1), (1, 1), (2, 1)],
    [(1, 0), (2, 0), (0, 1), (1, 1)],
    [(0, 0), (1, 0), (1, 1), (2, 1)],
    [(0, 0), (0, 1), (1, 1), (2, 1)],
    [(2, 0), (0, 1), (1, 1), (2, 1)],
];

struct Board {
    cells: [[u8; BOARD_W as usize]; BOARD_H as usize],
}

impl Board {
    fn new() -> Self {
        Self {
            cells: [[0; BOARD_W as usize]; BOARD_H as usize],
        }
    }

    fn can_place(&self, piece: &Piece) -> bool {
        for (x, y) in piece.blocks() {
            if x < 0 || x >= BOARD_W || y >= BOARD_H {
                return false;
            }
            if y >= 0 && self.cells[y as usize][x as usize] != 0 {
                return false;
            }
        }
        true
    }

    fn draw(&self, renderer: &mut Renderer, x: i32, y: i32) {
        for row in 0..BOARD_H as usize {
            for col in 0..BOARD_W as usize {
                let value = self.cells[row][col];
                if value != 0 {
                    let color = piece_color((value - 1) as usize);
                    unsafe {
                        renderer.fill_rect(
                            x + col as i32 * CELL + 1,
                            y + row as i32 * CELL + 1,
                            CELL - 2,
                            CELL - 2,
                            color,
                        );
                    }
                }
            }
        }

        for row in 0..=BOARD_H {
            unsafe {
                renderer.fill_rect(
                    x,
                    y + row as i32 * CELL,
                    BOARD_W * CELL,
                    1,
                    renderer.color(34, 48, 74),
                );
            }
        }
        for col in 0..=BOARD_W {
            unsafe {
                renderer.fill_rect(
                    x + col as i32 * CELL,
                    y,
                    1,
                    BOARD_H * CELL,
                    renderer.color(34, 48, 74),
                );
            }
        }
    }

    fn clear_lines(&mut self) -> usize {
        let mut cleared = 0usize;
        let mut y = BOARD_H - 1;
        loop {
            let full = self.cells[y as usize].iter().all(|cell| *cell != 0);
            if full {
                cleared += 1;
                let mut yy = y;
                while yy > 0 {
                    self.cells[yy as usize] = self.cells[(yy - 1) as usize];
                    yy -= 1;
                }
                self.cells[0] = [0; BOARD_W as usize];
            } else if y == 0 {
                break;
            } else {
                y -= 1;
            }
        }
        cleared
    }
}

struct Mascot;

impl Mascot {
    const ART: [&'static str; 18] = [
        "....*****....",
        "...*#####*...",
        "..*##...##*..",
        ".*##.ooo.##*.",
        ".*##.o.o.##*.",
        ".*##.ooo.##*.",
        "..*##...##*..",
        "...*#####*...",
        "....*###*....",
        "....*###*....",
        ".....*#*.....",
        "....*###*....",
        "...*##.##*...",
        "..*##...##*..",
        ".*##.....##*.",
        "*##.......##*",
        "...*.....*...",
        "....*****....",
    ];

    fn new() -> Self {
        Self
    }

    fn draw(&self, renderer: &mut Renderer, x: i32, y: i32, scale: i32) {
        for (row, line) in Self::ART.iter().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                let color = match ch {
                    '*' => renderer.color(244, 214, 92),
                    '#' => renderer.color(26, 28, 40),
                    '.' => renderer.color(240, 208, 196),
                    'o' => renderer.color(248, 248, 252),
                    _ => continue,
                };
                unsafe {
                    renderer.fill_rect(
                        x + col as i32 * scale,
                        y + row as i32 * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
    }
}

fn eq_ascii(line: &[u16], expected: &[u8]) -> bool {
    line.len() == expected.len()
        && line
            .iter()
            .zip(expected.iter())
            .all(|(actual, wanted)| *actual == *wanted as u16)
}
