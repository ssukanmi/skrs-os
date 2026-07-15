use volatile::Volatile;

use crate::vga::color_code::ColorCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ScreenChar {
    pub char: u8,
    pub color: ColorCode,
}

impl ScreenChar {
    /// Create a new instance with the given char and
    /// [`ColorCode`]
    pub const fn new(char: u8, color: ColorCode) -> Self {
        Self { char, color }
    }
}

impl Default for ScreenChar {
    /// Create a default Screen char with Space as char
    /// value, and with the default [`ColorCode`]
    fn default() -> Self {
        Self {
            char: b' ',
            color: ColorCode::default(),
        }
    }
}

#[repr(transparent)]
pub struct Buffer<const W: usize, const H: usize> {
    pub chars: [[Volatile<ScreenChar>; W]; H],
}

impl<const W: usize, const H: usize> Default for Buffer<W, H> {
    fn default() -> Self {
        Self {
            chars: core::array::from_fn(|_| {
                core::array::from_fn(|_| Volatile::new(ScreenChar::default()))
            }),
        }
    }
}

impl<const W: usize, const H: usize> Buffer<W, H> {
    /// Returns a mutable reference to the memory-mapped VGA text buffer
    /// at `address`.
    pub unsafe fn at(address: usize) -> &'static mut Self {
        unsafe { &mut *(address as *mut Self) }
    }
}
