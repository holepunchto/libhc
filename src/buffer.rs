use crate::bindings::hc_buf_t;
use crate::borrow;

impl hc_buf_t {
    pub unsafe fn as_slice<'a>(self) -> &'a [u8] {
        unsafe { borrow(self.buffer, self.len) }
    }
}
