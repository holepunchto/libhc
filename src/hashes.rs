use std::ffi::c_int;
use std::sync::OnceLock;

use crate::bindings::{hc_hashes_t as Hashes, hc_manifest_t};
use crate::crypto::{Hash, NAMESPACE};
use crate::sodium::{Hasher, generichash};
use crate::{output, schema};

static HASHES: OnceLock<Hashes> = OnceLock::new();

pub fn hashes() -> &'static Hashes {
    HASHES.get_or_init(|| {
        let ns = generichash(NAMESPACE, None);
        let namespace_hash = |index| Hasher::new().update(&ns).update(&[index]).finalize();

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
pub unsafe extern "C" fn hc_hashes_replicate(
    out: *mut Hash,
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

    let result = generichash(&input, Some(handshake_hash));

    unsafe { out.write(result) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_hashes_tree_signable(
    out: *mut [u8; 112],
    manifest_hash: &Hash,
    tree_hash: &Hash,
    length: u64,
    fork: u64,
) {
    let mut result = [0; 112];
    result[..32].copy_from_slice(&hashes().tree);
    result[32..64].copy_from_slice(manifest_hash);
    result[64..96].copy_from_slice(tree_hash);
    result[96..104].copy_from_slice(&length.to_le_bytes());
    result[104..].copy_from_slice(&fork.to_le_bytes());

    unsafe { out.write(result) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_hashes_manifest(out: *mut Hash, manifest: &hc_manifest_t) -> c_int {
    let mut bytes = Vec::new();

    let result = schema::encode(manifest, &mut bytes).map(|()| {
        Hasher::new()
            .update(&hashes().manifest)
            .update(&bytes)
            .finalize()
    });

    unsafe { output(out, result) }
}
