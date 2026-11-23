pub mod renderer;

use self::renderer::Renderer;
use crate::uefi::{InputKey, SimpleTextInputProtocol, SystemTable};

const LIVES_START: usize = 3;
const FRAME_DELAY_US: usize = 3_000;
const BALL_SPEED: i32 = 6;
const PADDLE_STEP: i32 = 4;
const HOLD_FRAMES: u32 = 2;

pub fn matches(line: &[u16]) -> bool {
    eq_ascii(line, b"breakout") || eq_ascii(line, b"game")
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

    let width = renderer.width as i32;
    let height = renderer.height as i32;
    let paddle_w = (width / 5).max(150);
    let paddle_h = (height / 80).max(14);
    let paddle_y = height - 40;
    let ball_size = (width / 120).max(10);
    let mut paddle_x = (width - paddle_w) / 2;
    let mut ball_x = width / 2 - ball_size / 2;
    let mut ball_y = paddle_y - ball_size - 14;
    let mut ball_vx = BALL_SPEED;
    let mut ball_vy = -BALL_SPEED;
    let mut lives = LIVES_START;
    let mut key = InputKey {
        scan_code: 0,
        unicode_char: 0,
    };
    let mut bricks = Bricks::new(width, height);
    let mut move_dir = 0i32;
    let mut move_frames = 0u32;

    unsafe {
        renderer.clear(renderer.color(10, 14, 24));
    }

    loop {
        if !poll_input(con_in, &mut key, &mut move_dir, &mut move_frames) {
            return;
        }

        if move_frames > 0 {
            paddle_x += move_dir * PADDLE_STEP;
            move_frames -= 1;
        }

        if paddle_x < 0 {
            paddle_x = 0;
        }
        if paddle_x > width - paddle_w {
            paddle_x = width - paddle_w;
        }

        step_ball(
            &mut ball_x,
            &mut ball_y,
            &mut ball_vx,
            &mut ball_vy,
            ball_size,
            paddle_x,
            paddle_y,
            paddle_w,
            width,
            height,
            &mut bricks,
        );

        if ball_y > height {
            lives = lives.saturating_sub(1);
            if lives == 0 {
                render_game_over(
                    &mut renderer,
                    &bricks,
                    paddle_x,
                    paddle_y,
                    paddle_w,
                    ball_x,
                    ball_y,
                    ball_size,
                );
                wait_for_quit(con_in);
                return;
            }

            reset_ball(
                &mut ball_x,
                &mut ball_y,
                &mut ball_vx,
                &mut ball_vy,
                width,
                paddle_y,
                ball_size,
            );
            paddle_x = (width - paddle_w) / 2;
        }

        render_frame(
            &mut renderer,
            &bricks,
            paddle_x,
            paddle_y,
            paddle_w,
            paddle_h,
            ball_x,
            ball_y,
            ball_size,
            lives,
        );
        unsafe {
            renderer.present();
        }

        if bricks.remaining == 0 {
            render_game_over(
                &mut renderer,
                &bricks,
                paddle_x,
                paddle_y,
                paddle_w,
                ball_x,
                ball_y,
                ball_size,
            );
            unsafe {
                renderer.present();
            }
            wait_for_quit(con_in);
            return;
        }

        wait_frame(system_table.boot_services);
    }
}

fn render_frame(
    renderer: &mut Renderer,
    bricks: &Bricks,
    paddle_x: i32,
    paddle_y: i32,
    paddle_w: i32,
    paddle_h: i32,
    ball_x: i32,
    ball_y: i32,
    ball_size: i32,
    lives: usize,
) {
    unsafe {
        renderer.clear(renderer.color(10, 14, 24));
        renderer.draw_border(renderer.color(34, 48, 74));
        bricks.draw(renderer);
        renderer.fill_rect(
            paddle_x,
            paddle_y,
            paddle_w,
            paddle_h,
            renderer.color(232, 232, 240),
        );
        renderer.fill_rect(
            ball_x,
            ball_y,
            ball_size,
            ball_size,
            renderer.color(248, 214, 94),
        );

        for life in 0..lives {
            let x = 18 + (life as i32) * 20;
            renderer.fill_rect(x, 16, 12, 12, renderer.color(236, 92, 92));
        }
    }
}

fn render_game_over(
    renderer: &mut Renderer,
    bricks: &Bricks,
    paddle_x: i32,
    paddle_y: i32,
    paddle_w: i32,
    ball_x: i32,
    ball_y: i32,
    ball_size: i32,
) {
    unsafe {
        renderer.clear(renderer.color(15, 8, 14));
        renderer.draw_border(renderer.color(140, 24, 24));
        bricks.draw(renderer);
        renderer.fill_rect(
            paddle_x,
            paddle_y,
            paddle_w,
            14,
            renderer.color(180, 180, 190),
        );
        renderer.fill_rect(
            ball_x,
            ball_y,
            ball_size,
            ball_size,
            renderer.color(248, 214, 94),
        );
        renderer.fill_rect(
            renderer.width as i32 / 2 - 90,
            renderer.height as i32 / 2 - 24,
            180,
            48,
            renderer.color(220, 40, 40),
        );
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

fn poll_input(
    con_in: *mut SimpleTextInputProtocol,
    key: &mut InputKey,
    move_dir: &mut i32,
    move_frames: &mut u32,
) -> bool {
    const KEY_A: u16 = b'a' as u16;
    const KEY_A_UPPER: u16 = b'A' as u16;
    const KEY_D: u16 = b'd' as u16;
    const KEY_D_UPPER: u16 = b'D' as u16;
    const KEY_Q: u16 = b'q' as u16;
    const KEY_Q_UPPER: u16 = b'Q' as u16;

    let status = unsafe { ((*con_in).read_key_stroke)(con_in, key as *mut InputKey) };
    if status != 0 {
        return true;
    }

    match key.unicode_char {
        KEY_A | KEY_A_UPPER => {
            *move_dir = -1;
            *move_frames = HOLD_FRAMES;
        }
        KEY_D | KEY_D_UPPER => {
            *move_dir = 1;
            *move_frames = HOLD_FRAMES;
        }
        KEY_Q | KEY_Q_UPPER => return false,
        _ => match key.scan_code {
            0x0004 => {
                *move_dir = -1;
                *move_frames = HOLD_FRAMES;
            }
            0x0003 => {
                *move_dir = 1;
                *move_frames = HOLD_FRAMES;
            }
            _ => {}
        },
    }

    true
}

fn step_ball(
    ball_x: &mut i32,
    ball_y: &mut i32,
    ball_vx: &mut i32,
    ball_vy: &mut i32,
    ball_size: i32,
    paddle_x: i32,
    paddle_y: i32,
    paddle_w: i32,
    width: i32,
    height: i32,
    bricks: &mut Bricks,
) {
    let next_x = *ball_x + *ball_vx;
    let next_y = *ball_y + *ball_vy;

    if next_x <= 8 || next_x + ball_size >= width - 8 {
        *ball_vx = -*ball_vx;
    }

    if next_y <= 40 {
        *ball_vy = -*ball_vy;
    }

    let paddle_top = paddle_y - ball_size;
    if *ball_vy > 0 && next_y + ball_size >= paddle_top && next_y <= paddle_y + 14 {
        let ball_center = next_x + ball_size / 2;
        if ball_center >= paddle_x && ball_center <= paddle_x + paddle_w {
            let hit = ball_center - paddle_x;
            let thirds = paddle_w / 3;
            *ball_vy = -BALL_SPEED;
            *ball_vx = if hit < thirds {
                -BALL_SPEED
            } else if hit > thirds * 2 {
                BALL_SPEED
            } else {
                1.max((*ball_vx).abs() / 2)
            };
        }
    }

    if bricks.collide(next_x, next_y, ball_size) {
        *ball_vy = -*ball_vy;
    }

    *ball_x += *ball_vx;
    *ball_y += *ball_vy;

    if *ball_y > height {
        *ball_x = width / 2 - ball_size / 2;
        *ball_y = paddle_y - ball_size - 12;
        *ball_vx = BALL_SPEED;
        *ball_vy = -BALL_SPEED;
    }
}

fn reset_ball(
    ball_x: &mut i32,
    ball_y: &mut i32,
    ball_vx: &mut i32,
    ball_vy: &mut i32,
    width: i32,
    paddle_y: i32,
    ball_size: i32,
) {
    *ball_x = width / 2 - ball_size / 2;
    *ball_y = paddle_y - ball_size - 12;
    *ball_vx = BALL_SPEED;
    *ball_vy = -BALL_SPEED;
}

fn eq_ascii(line: &[u16], expected: &[u8]) -> bool {
    line.len() == expected.len()
        && line
            .iter()
            .zip(expected.iter())
            .all(|(actual, wanted)| *actual == *wanted as u16)
}

struct Bricks {
    rows: usize,
    cols: usize,
    cells: [[bool; 12]; 5],
    remaining: usize,
    start_x: i32,
    start_y: i32,
    brick_w: i32,
    brick_h: i32,
    gap: i32,
}

impl Bricks {
    fn new(width: i32, height: i32) -> Self {
        let rows = 5;
        let cols = 12;
        let cells = [[true; 12]; 5];
        let remaining = rows * cols;
        let gap = 6;
        let start_x = 20;
        let start_y = 52;
        let brick_w = ((width - 40) / cols as i32 - gap).max(22);
        let brick_h = (height / 28).max(16);

        Self {
            rows,
            cols,
            cells,
            remaining,
            start_x,
            start_y,
            brick_w,
            brick_h,
            gap,
        }
    }

    fn draw(&self, renderer: &mut Renderer) {
        for row in 0..self.rows {
            for col in 0..self.cols {
                if self.cells[row][col] {
                    let x = self.start_x + (col as i32) * (self.brick_w + self.gap);
                    let y = self.start_y + (row as i32) * (self.brick_h + self.gap);
                    let color = match row {
                        0 => renderer.color(240, 90, 90),
                        1 => renderer.color(240, 170, 70),
                        2 => renderer.color(240, 230, 80),
                        3 => renderer.color(100, 210, 140),
                        _ => renderer.color(90, 150, 240),
                    };
                    unsafe {
                        renderer.fill_rect(x, y, self.brick_w, self.brick_h, color);
                    }
                }
            }
        }
    }

    fn collide(&mut self, next_x: i32, next_y: i32, ball_size: i32) -> bool {
        let bx1 = next_x;
        let by1 = next_y;
        let bx2 = next_x + ball_size;
        let by2 = next_y + ball_size;

        for row in 0..self.rows {
            for col in 0..self.cols {
                if !self.cells[row][col] {
                    continue;
                }

                let x = self.start_x + (col as i32) * (self.brick_w + self.gap);
                let y = self.start_y + (row as i32) * (self.brick_h + self.gap);
                let x2 = x + self.brick_w;
                let y2 = y + self.brick_h;

                if bx1 < x2 && bx2 > x && by1 < y2 && by2 > y {
                    self.cells[row][col] = false;
                    self.remaining = self.remaining.saturating_sub(1);
                    return true;
                }
            }
        }

        false
    }
}
