use std::ffi::{c_int, c_void};
use std::mem;

use crate::{Result, borrow, check};

unsafe extern "C" {
    fn hc__array_grow_(array: *mut c_void, elem_size: usize, min_capacity: usize) -> c_int;
}

// Mirrors HC__ARRAY. The buffer is allocated and freed by C, so it is grown
// through C as well, as Rust may not share the C heap on Windows.
#[repr(C)]
pub struct Array<T> {
    buffers: *mut T,
    length: usize,
    capacity: usize,
}

impl<T: Copy> Array<T> {
    pub fn as_slice(&self) -> &[T] {
        unsafe { borrow(self.buffers, self.length) }
    }

    fn grow(&mut self, min_capacity: usize) -> Result {
        let array = (self as *mut Self).cast();

        check(unsafe { hc__array_grow_(array, mem::size_of::<T>(), min_capacity) })
    }

    pub fn push(&mut self, value: T) -> Result {
        if self.length == self.capacity {
            self.grow(self.length + 1)?;
        }

        unsafe { self.buffers.add(self.length).write(value) };
        self.length += 1;
        Ok(())
    }

    pub fn truncate(&mut self, length: usize) {
        self.length = self.length.min(length);
    }
}
