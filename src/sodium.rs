use std::ffi::c_int;
use std::ptr;

use crate::bindings::*;
use crate::crypto::Hash;

#[unsafe(no_mangle)]
pub extern "C" fn hc_init() -> c_int {
    unsafe { sodium_init() }
}

pub fn generichash(input: &[u8], key: Option<&[u8]>) -> Hash {
    let (key, keylen) = key.map_or((ptr::null(), 0), |key| (key.as_ptr(), key.len()));
    let mut out = Hash::default();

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

    out
}

pub struct Hasher(crypto_generichash_state);

impl Hasher {
    pub fn new() -> Self {
        let mut state = crypto_generichash_state::default();
        unsafe { crypto_generichash_init(&mut state, ptr::null(), 0, size_of::<Hash>()) };
        Self(state)
    }

    pub fn update(&mut self, input: &[u8]) -> &mut Self {
        unsafe { crypto_generichash_update(&mut self.0, input.as_ptr(), input.len() as u64) };
        self
    }

    pub fn finalize(&mut self) -> Hash {
        let mut out = Hash::default();
        unsafe { crypto_generichash_final(&mut self.0, out.as_mut_ptr(), out.len()) };
        out
    }
}

pub fn sign_keypair(seed: Option<&[u8; 32]>) -> ([u8; 32], [u8; 64]) {
    let mut pk = [0; 32];
    let mut sk = [0; 64];

    match seed {
        Some(seed) => unsafe {
            crypto_sign_seed_keypair(pk.as_mut_ptr(), sk.as_mut_ptr(), seed.as_ptr())
        },
        None => unsafe { crypto_sign_keypair(pk.as_mut_ptr(), sk.as_mut_ptr()) },
    };

    (pk, sk)
}

pub fn sign_public_key(sk: &[u8; 64]) -> [u8; 32] {
    let mut pk = [0; 32];
    unsafe { crypto_sign_ed25519_sk_to_pk(pk.as_mut_ptr(), sk.as_ptr()) };
    pk
}

pub fn sign(msg: &[u8], sk: &[u8; 64]) -> [u8; 64] {
    let mut sig = [0; 64];

    unsafe {
        crypto_sign_detached(
            sig.as_mut_ptr(),
            ptr::null_mut(),
            msg.as_ptr(),
            msg.len() as u64,
            sk.as_ptr(),
        )
    };

    sig
}

pub fn verify(sig: &[u8; 64], msg: &[u8], pk: &[u8; 32]) -> bool {
    unsafe {
        crypto_sign_verify_detached(sig.as_ptr(), msg.as_ptr(), msg.len() as u64, pk.as_ptr()) == 0
    }
}

pub fn random_bytes(buf: &mut [u8]) {
    unsafe { randombytes_buf(buf.as_mut_ptr().cast(), buf.len()) };
}
