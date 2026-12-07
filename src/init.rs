use std::ffi::c_int;

use crate::sodium;

#[unsafe(no_mangle)]
pub extern "C" fn hc_init() -> c_int {
    sodium::init()
}
