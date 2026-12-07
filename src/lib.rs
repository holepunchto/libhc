use std::collections::TryReserveError;
use std::ffi::c_int;
use std::slice;

mod array;
mod buffer;
mod crypto;
mod db;
mod flat_tree;
mod hashes;
mod keys;
mod merkle_tree;
mod schema;
mod sodium;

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
