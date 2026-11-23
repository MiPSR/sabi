pub struct Surface {
    pub width: usize,
    pub height: usize,
}

pub struct Pane {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Surface {
    pub const fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }
}

impl Pane {
    pub const fn new(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}
