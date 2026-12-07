use crate::bindings::{hc_crypto_keypair_t as Keypair, hc_crypto_node_t as Node, hc_hash_t};
use crate::sodium::{self, Hasher, generichash};
use crate::{borrow, borrow_mut};

const LEAF_TYPE: u8 = 0x00;
const PARENT_TYPE: u8 = 0x01;
const ROOT_TYPE: u8 = 0x02;

pub const NAMESPACE: &[u8] = b"hypercore";

pub type Hash = hc_hash_t;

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

pub fn tree(roots: &[Node]) -> Hash {
    let mut hasher = Hasher::new();
    hasher.update(&[ROOT_TYPE]);

    for root in roots {
        hasher
            .update(&root.hash)
            .update(&root.index.to_le_bytes())
            .update(&root.size.to_le_bytes());
    }

    hasher.finalize()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_tree(out: *mut Hash, roots: *const Node, count: usize) {
    let result = tree(unsafe { borrow(roots, count) });

    unsafe { out.write(result) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_hash(out: *mut Hash, data: *const u8, len: usize) {
    let result = generichash(unsafe { borrow(data, len) }, None);

    unsafe { out.write(result) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_discovery_key(out: *mut Hash, key: &[u8; 32]) {
    let result = generichash(NAMESPACE, Some(key));

    unsafe { out.write(result) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_crypto_random_bytes(buf: *mut u8, len: usize) {
    sodium::random_bytes(unsafe { borrow_mut(buf, len) });
}
