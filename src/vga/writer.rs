use core::ascii::Char;

use volatile::Volatile;

use crate::vga::color_code::ColorCode;
use crate::vga::screen_char::{Buffer, ScreenChar};

/// Physical address of the memory-mapped VGA text buffer.
const VGA_BUFFER_PTR: usize = 0xb8000;

pub struct Writer<const W: usize, const H: usize> {
    cursor_position: usize,
    current_row: usize,
    color: ColorCode,
    screen_buffer: &'static mut Buffer<W, H>,
}

impl<const W: usize, const H: usize> Default for Writer<W, H> {
    fn default() -> Self {
        Self {
            cursor_position: 0,
            current_row: 0,
            color: ColorCode::default(),
            // Safety: VGA_BUFFER_PTR is the well-known physical address of
            // the memory-mapped VGA text buffer.
            screen_buffer: unsafe { Buffer::at(VGA_BUFFER_PTR) },
        }
    }
}

#[allow(dead_code)]
impl<const W: usize, const H: usize> Writer<W, H> {
    pub fn write_byte(&mut self, byte: u8) {
        if let Some(c) = Char::from_u8(byte) {
            match c {
                Char::LineFeed => self.new_line(),
                Char::Backspace | Char::Delete => self.backspace(),
                c if !c.is_control() => self.write_raw(c.to_u8()),
                _ => {}
            }
        } else {
            self.write_raw(0xfe);
        }
    }

    fn write_raw(&mut self, byte: u8) {
        if self.cursor_position >= W {
            self.new_line();
        }
        let row = self.current_row;
        let col = self.cursor_position;
        let color = self.color;
        self.screen_buffer.chars[row][col].write(ScreenChar { char: byte, color });
        self.cursor_position += 1;
    }

    fn new_line(&mut self) {
        if self.current_row + 1 < H {
            self.current_row += 1;
        } else {
            self.scroll_down();
        }
        self.cursor_position = 0;
    }

    fn scroll_down(&mut self) {
        for row in 1..H {
            for col in 0..W {
                let character = self.screen_buffer.chars[row][col].read();
                self.screen_buffer.chars[row - 1][col].write(character);
            }
        }
        self.clear_row(H - 1);
    }

    fn clear_row(&mut self, row: usize) {
        let blank = ScreenChar {
            char: b' ',
            color: self.color,
        };

        for col in 0..W {
            self.screen_buffer.chars[row][col].write(blank);
        }
    }

    fn backspace(&mut self) {
        if self.cursor_position == 0 {
            if self.current_row == 0 {
                return;
            }
            self.current_row -= 1;
            self.cursor_position = W;
        }
        self.cursor_position -= 1;
        let row = self.current_row;
        let col = self.cursor_position;
        self.screen_buffer.chars[row][col].write(ScreenChar::default());
    }

    fn clear(&mut self) {
        self.screen_buffer
            .chars
            .fill_with(|| core::array::from_fn(|_| Volatile::new(ScreenChar::default())));
        self.cursor_position = 0;
        self.current_row = 0;
    }
}

impl<const W: usize, const H: usize> core::fmt::Write for Writer<W, H> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for byte in s.bytes() {
            // match byte {
            //     // printable ASCII byte or newline
            //     0x20..=0x7e | b'\n' => self.write_byte(byte),
            //     // not part of printable ASCII range
            //     _ => self.write_byte(0xfe),
            // }
            self.write_byte(byte);
        }
        Ok(())
    }
}
