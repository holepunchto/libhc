use std::ffi::{c_int, c_void};
use std::ptr;

// Mirrors crypto_generichash_state from libsodium.
#[repr(C, align(64))]
struct GenerichashState([u8; 384]);

unsafe extern "C" {
    fn crypto_generichash(
        out: *mut u8,
        outlen: usize,
        input: *const u8,
        inlen: u64,
        key: *const u8,
        keylen: usize,
    ) -> c_int;

    fn crypto_generichash_init(
        state: *mut GenerichashState,
        key: *const u8,
        keylen: usize,
        outlen: usize,
    ) -> c_int;

    fn crypto_generichash_update(
        state: *mut GenerichashState,
        input: *const u8,
        inlen: u64,
    ) -> c_int;

    fn crypto_generichash_final(state: *mut GenerichashState, out: *mut u8, outlen: usize)
    -> c_int;

    fn crypto_sign_keypair(pk: *mut u8, sk: *mut u8) -> c_int;

    fn crypto_sign_seed_keypair(pk: *mut u8, sk: *mut u8, seed: *const u8) -> c_int;

    fn crypto_sign_ed25519_sk_to_pk(pk: *mut u8, sk: *const u8) -> c_int;

    fn crypto_sign_detached(
        sig: *mut u8,
        siglen: *mut u64,
        m: *const u8,
        mlen: u64,
        sk: *const u8,
    ) -> c_int;

    fn crypto_sign_verify_detached(sig: *const u8, m: *const u8, mlen: u64, pk: *const u8)
    -> c_int;

    fn randombytes_buf(buf: *mut c_void, size: usize);

    fn sodium_init() -> c_int;
}

// Returns 0 on success, 1 if already initialised and -1 on failure.
pub fn init() -> c_int {
    unsafe { sodium_init() }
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

pub struct Hasher(GenerichashState);

impl Hasher {
    pub fn new() -> Self {
        let mut state = GenerichashState([0; 384]);
        unsafe { crypto_generichash_init(&mut state, ptr::null(), 0, 32) };
        Self(state)
    }

    pub fn update(mut self, input: &[u8]) -> Self {
        unsafe { crypto_generichash_update(&mut self.0, input.as_ptr(), input.len() as u64) };
        self
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let mut out = [0; 32];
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
