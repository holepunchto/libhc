use std::collections::TryReserveError;
use std::ffi::c_int;
use std::slice;

mod bindings;
mod crypto;
mod db;
mod flat_tree;
mod hashes;
mod hypercore;
mod keys;
mod manifest;
mod merkle_tree;
mod schema;
mod sodium;
mod store;

pub struct Error;

pub type Result<T = ()> = std::result::Result<T, Error>;

impl From<TryReserveError> for Error {
    fn from(_: TryReserveError) -> Self {
        Error
    }
}

fn check(status: c_int) -> Result {
    if status < 0 { Err(Error) } else { Ok(()) }
}

// Outputs from C are raw pointers written once the result is ready, as callers
// may pass an output that overlaps an input.
unsafe fn output<T>(out: *mut T, result: Result<T>) -> c_int {
    status(result.map(|value| unsafe { out.write(value) }))
}

fn status(result: Result) -> c_int {
    match result {
        Ok(()) => 0,
        Err(Error) => -1,
    }
}

unsafe fn borrow<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if len == 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(ptr, len) }
    }
}

unsafe fn borrow_mut<'a, T>(ptr: *mut T, len: usize) -> &'a mut [T] {
    if len == 0 {
        &mut []
    } else {
        unsafe { slice::from_raw_parts_mut(ptr, len) }
    }
}
