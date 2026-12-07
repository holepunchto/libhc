use std::ffi::c_int;
use std::sync::OnceLock;

use crate::crypto::NAMESPACE;
use crate::sodium::generichash;

type Hash = [u8; 32];

#[repr(C)]
pub struct Hashes {
    tree: Hash,
    replicate_initiator: Hash,
    replicate_responder: Hash,
    manifest: Hash,
    default_namespace: Hash,
    default_encryption: Hash,
}

static HASHES: OnceLock<Hashes> = OnceLock::new();

fn hashes() -> &'static Hashes {
    HASHES.get_or_init(|| {
        let mut ns = [0; 33];
        generichash(&mut ns[..32], NAMESPACE, None);

        let mut namespace_hash = |index| {
            ns[32] = index;

            let mut out = [0; 32];
            generichash(&mut out, &ns, None);
            out
        };

        Hashes {
            tree: namespace_hash(0),
            replicate_initiator: namespace_hash(1),
            replicate_responder: namespace_hash(2),
            manifest: namespace_hash(3),
            default_namespace: namespace_hash(4),
            default_encryption: namespace_hash(5),
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn hc_hashes() -> *const Hashes {
    hashes()
}

#[unsafe(no_mangle)]
pub extern "C" fn hc_hashes_replicate(
    out: &mut Hash,
    is_initiator: c_int,
    key: &Hash,
    handshake_hash: &Hash,
) {
    let hashes = hashes();

    let mut input = [0; 64];
    input[..32].copy_from_slice(if is_initiator != 0 {
        &hashes.replicate_initiator
    } else {
        &hashes.replicate_responder
    });
    input[32..].copy_from_slice(key);

    generichash(out, &input, Some(handshake_hash));
}

#[unsafe(no_mangle)]
pub extern "C" fn hc_hashes_tree_signable(
    out: &mut [u8; 112],
    manifest_hash: &Hash,
    tree_hash: &Hash,
    length: u64,
    fork: u64,
) {
    out[..32].copy_from_slice(&hashes().tree);
    out[32..64].copy_from_slice(manifest_hash);
    out[64..96].copy_from_slice(tree_hash);
    out[96..104].copy_from_slice(&length.to_le_bytes());
    out[104..].copy_from_slice(&fork.to_le_bytes());
}
