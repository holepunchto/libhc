use std::ffi::c_int;
use std::ptr;

use crate::bindings::*;
use crate::{Result, check};

type Encoder<T> = unsafe extern "C" fn(*mut compact_state_t, *const T) -> c_int;
type Decoder<T> = unsafe extern "C" fn(*mut compact_state_t, *mut T) -> c_int;
type Destructor<T> = unsafe extern "C" fn(*mut T);

pub trait Encode: Sized {
    const PREENCODE: Encoder<Self>;
    const ENCODE: Encoder<Self>;
}

pub trait Decode: Sized + Default {
    const DECODE: Decoder<Self>;
    const DESTROY: Destructor<Self>;
}

macro_rules! record {
    ($type:ty, $preencode:ident, $encode:ident) => {
        impl Encode for $type {
            const PREENCODE: Encoder<Self> = $preencode;
            const ENCODE: Encoder<Self> = $encode;
        }
    };
    ($type:ty, $preencode:ident, $encode:ident, $decode:ident, $destroy:ident) => {
        record!($type, $preencode, $encode);

        impl Decode for $type {
            const DECODE: Decoder<Self> = $decode;
            const DESTROY: Destructor<Self> = $destroy;
        }
    };
}

record!(
    hc_tree_node_t,
    hc_tree_node_preencode,
    hc_tree_node_encode,
    hc_tree_node_decode,
    hc_tree_node_destroy
);
record!(
    hc_head_t,
    hc_head_preencode,
    hc_head_encode,
    hc_head_decode,
    hc_head_destroy
);
record!(
    hc_store_head_t,
    hc_store_head_preencode,
    hc_store_head_encode,
    hc_store_head_decode,
    hc_store_head_destroy
);
record!(
    hc_store_core_t,
    hc_store_core_preencode,
    hc_store_core_encode,
    hc_store_core_decode,
    hc_store_core_destroy
);
record!(hc_manifest_t, hc_manifest_preencode, hc_manifest_encode);

// Appends the encoding of `value` to `out`.
pub fn encode<T: Encode>(value: &T, out: &mut Vec<u8>) -> Result {
    let mut state = compact_state_t {
        start: 0,
        end: 0,
        buffer: ptr::null_mut(),
    };
    check(unsafe { T::PREENCODE(&mut state, value) })?;

    let start = out.len();
    out.try_reserve(state.end)?;
    out.resize(start + state.end, 0);

    let mut state = compact_state_t {
        start,
        end: out.len(),
        buffer: out.as_mut_ptr(),
    };

    let result = check(unsafe { T::ENCODE(&mut state, value) });
    if result.is_err() {
        out.truncate(start);
    }

    result
}

// Decoded records may borrow from `bytes`, so they are only lent to `f`.
pub fn decode<T: Decode, R>(bytes: &[u8], f: impl FnOnce(&T) -> R) -> Result<R> {
    let mut state = compact_state_t {
        start: 0,
        end: bytes.len(),
        buffer: bytes.as_ptr().cast_mut(),
    };

    let mut record = T::default();
    check(unsafe { T::DECODE(&mut state, &mut record) })?;

    let result = f(&record);
    unsafe { T::DESTROY(&mut record) };

    Ok(result)
}
