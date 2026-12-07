use std::ptr;

use crate::borrow;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Buf {
    pub len: usize,
    pub buffer: *mut u8,
}

impl Buf {
    pub const EMPTY: Self = Self {
        len: 0,
        buffer: ptr::null_mut(),
    };

    pub fn new(bytes: &[u8]) -> Self {
        Self {
            len: bytes.len(),
            buffer: bytes.as_ptr().cast_mut(),
        }
    }

    pub unsafe fn as_slice<'a>(self) -> &'a [u8] {
        unsafe { borrow(self.buffer, self.len) }
    }
}
