pub enum KeyEvent {
    Char(u8),
    Enter,
    Escape,
    Backspace,
    Unknown,
}

pub struct InputState {
    pub insert_mode: bool,
    pub shift: bool,
    pub ctrl: bool,
}

impl InputState {
    pub const fn new() -> Self {
        Self {
            insert_mode: false,
            shift: false,
            ctrl: false,
        }
    }

    pub fn handle_scancode(&mut self, scancode: u8) -> KeyEvent {
        match scancode {
            0x2A | 0x36 => {
                self.shift = true;
                KeyEvent::Unknown
            }
            0xAA | 0xB6 => {
                self.shift = false;
                KeyEvent::Unknown
            }
            0x1D => {
                self.ctrl = true;
                KeyEvent::Unknown
            }
            0x9D => {
                self.ctrl = false;
                KeyEvent::Unknown
            }
            0x1C => KeyEvent::Enter,
            0x01 => KeyEvent::Escape,
            0x0E => KeyEvent::Backspace,
            0x02..=0x0D => Self::map_letter(scancode, self.shift),
            0x10..=0x19 => Self::map_letter(scancode, self.shift),
            0x1E..=0x26 => Self::map_letter(scancode, self.shift),
            0x27..=0x2B => Self::map_letter(scancode, self.shift),
            0x2C..=0x32 => Self::map_letter(scancode, self.shift),
            0x33..=0x35 => Self::map_letter(scancode, self.shift),
            0x39 => KeyEvent::Char(b' '),
            _ => KeyEvent::Unknown,
        }
    }

    fn map_letter(scancode: u8, shift: bool) -> KeyEvent {
        let ch = match scancode {
            0x02 => b'1',
            0x03 => b'2',
            0x04 => b'3',
            0x05 => b'4',
            0x06 => b'5',
            0x07 => b'6',
            0x08 => b'7',
            0x09 => b'8',
            0x0A => b'9',
            0x0B => b'0',
            0x0C => b'-',
            0x0D => b'=',
            0x10 => b'q',
            0x11 => b'w',
            0x12 => b'e',
            0x13 => b'r',
            0x14 => b't',
            0x15 => b'y',
            0x16 => b'u',
            0x17 => b'i',
            0x18 => b'o',
            0x19 => b'p',
            0x1E => b'a',
            0x1F => b's',
            0x20 => b'd',
            0x21 => b'f',
            0x22 => b'g',
            0x23 => b'h',
            0x24 => b'j',
            0x25 => b'k',
            0x26 => b'l',
            0x27 => b';',
            0x28 => b'\'',
            0x29 => b'`',
            0x2C => b'z',
            0x2D => b'x',
            0x2E => b'c',
            0x2F => b'v',
            0x30 => b'b',
            0x31 => b'n',
            0x32 => b'm',
            0x33 => b',',
            0x34 => b'.',
            0x35 => b'/',
            _ => return KeyEvent::Unknown,
        };

        if shift {
            KeyEvent::Char(ch.to_ascii_uppercase())
        } else {
            KeyEvent::Char(ch)
        }
    }
}
