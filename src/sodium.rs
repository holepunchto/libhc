use std::ffi::c_int;
use std::ptr;

unsafe extern "C" {
    fn crypto_generichash(
        out: *mut u8,
        outlen: usize,
        input: *const u8,
        inlen: u64,
        key: *const u8,
        keylen: usize,
    ) -> c_int;
}

pub fn generichash(out: &mut [u8], input: &[u8], key: Option<&[u8]>) {
    let (key, keylen) = key.map_or((ptr::null(), 0), |key| (key.as_ptr(), key.len()));

    unsafe {
        crypto_generichash(
            out.as_mut_ptr(),
            out.len(),
            input.as_ptr(),
            input.len() as u64,
            key,
            keylen,
        )
    };
}
