use std::slice;

use crate::borrow;
use crate::sodium::{self, Hasher};

const LEAF_TYPE: u8 = 0x00;
const PARENT_TYPE: u8 = 0x01;
const ROOT_TYPE: u8 = 0x02;

pub(crate) const NAMESPACE: &[u8] = b"hypercore";

pub type Hash = [u8; 32];

#[repr(C)]
pub struct Keypair {
    public_key: [u8; 32],
    secret_key: [u8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node {
    pub index: u64,
    pub size: u64,
    pub hash: Hash,
}

// Outputs are raw pointers written once the result is ready, as C callers may
// pass an output that overlaps an input.

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_keypair(out: *mut Keypair, seed: Option<&[u8; 32]>) {
    let (public_key, secret_key) = sodium::sign_keypair(seed);

    unsafe {
        out.write(Keypair {
            public_key,
            secret_key,
        })
    };
}

#[unsafe(no_mangle)]
pub extern "C" fn hc_crypto_validate_keypair(keypair: &Keypair) -> bool {
    sodium::sign_public_key(&keypair.secret_key) == keypair.public_key
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_sign(
    sig: *mut [u8; 64],
    msg: *const u8,
    msg_len: usize,
    sk: &[u8; 64],
) {
    let result = sodium::sign(unsafe { borrow(msg, msg_len) }, sk);

    unsafe { sig.write(result) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_verify(
    sig: &[u8; 64],
    msg: *const u8,
    msg_len: usize,
    pk: &[u8; 32],
) -> bool {
    sodium::verify(sig, unsafe { borrow(msg, msg_len) }, pk)
}

pub fn data(data: &[u8]) -> Hash {
    Hasher::new()
        .update(&[LEAF_TYPE])
        .update(&(data.len() as u64).to_le_bytes())
        .update(data)
        .finalize()
}

pub fn parent(a: &Node, b: &Node) -> Hash {
    let (lo, hi) = if a.index > b.index { (b, a) } else { (a, b) };

    Hasher::new()
        .update(&[PARENT_TYPE])
        .update(&(lo.size + hi.size).to_le_bytes())
        .update(&lo.hash)
        .update(&hi.hash)
        .finalize()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_data(out: *mut Hash, bytes: *const u8, len: usize) {
    let result = data(unsafe { borrow(bytes, len) });

    unsafe { out.write(result) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_parent(out: *mut Hash, a: &Node, b: &Node) {
    let result = parent(a, b);

    unsafe { out.write(result) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_tree(out: *mut Hash, roots: *const Node, count: usize) {
    let roots = unsafe { borrow(roots, count) };

    let result = roots
        .iter()
        .fold(Hasher::new().update(&[ROOT_TYPE]), |hasher, root| {
            hasher
                .update(&root.hash)
                .update(&root.index.to_le_bytes())
                .update(&root.size.to_le_bytes())
        })
        .finalize();

    unsafe { out.write(result) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_hash(out: *mut Hash, data: *const u8, len: usize) {
    let mut result = [0; 32];
    sodium::generichash(&mut result, unsafe { borrow(data, len) }, None);

    unsafe { out.write(result) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_discovery_key(out: *mut Hash, key: &[u8; 32]) {
    let mut result = [0; 32];
    sodium::generichash(&mut result, NAMESPACE, Some(key));

    unsafe { out.write(result) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_random_bytes(buf: *mut u8, len: usize) {
    if len == 0 {
        return;
    }

    sodium::random_bytes(unsafe { slice::from_raw_parts_mut(buf, len) });
}
