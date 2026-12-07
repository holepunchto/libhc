use std::ffi::{c_int, c_void};
use std::mem;

use crate::bindings::*;
use crate::hashes::hashes;

unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_manifest_init_single_signer(
    manifest: *mut hc_manifest_t,
    keypair: &hc_crypto_keypair_t,
) -> c_int {
    // Allocated with malloc, as hc_manifest_destroy releases it with free.
    let signers: *mut hc_signer_t = unsafe { malloc(mem::size_of::<hc_signer_t>()) }.cast();

    if signers.is_null() {
        return -1;
    }

    unsafe {
        signers.write(hc_signer_t {
            signature: HC_SIGNATURE_FUNC_ED25519.into(),
            namespace: hashes().default_namespace,
            public_key: keypair.public_key,
        })
    };

    unsafe {
        manifest.write(hc_manifest_t {
            version: 1,
            hash: HC_HASH_FUNC_BLAKE2B.into(),
            quorum: 1,
            signers,
            signers_len: 1,
            ..Default::default()
        })
    };

    0
}
