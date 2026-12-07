use std::ffi::c_int;
use std::marker::PhantomData;
use std::ops::Deref;

use crate::bindings::*;
use crate::{Result, check};

type Encoder<T> = unsafe extern "C" fn(*mut compact_state_t, *const T) -> c_int;
type Decoder<T> = unsafe extern "C" fn(*mut compact_state_t, *mut T) -> c_int;
type Destructor<T> = unsafe extern "C" fn(*mut T);

pub trait Record: Sized + Default {
    const PREENCODE: Encoder<Self>;
    const ENCODE: Encoder<Self>;
    const DECODE: Decoder<Self>;
    const DESTROY: Destructor<Self>;
}

macro_rules! records {
    ($($type:ty => $preencode:ident, $encode:ident, $decode:ident, $destroy:ident;)*) => {
        $(
            impl Record for $type {
                const PREENCODE: Encoder<Self> = $preencode;
                const ENCODE: Encoder<Self> = $encode;
                const DECODE: Decoder<Self> = $decode;
                const DESTROY: Destructor<Self> = $destroy;
            }
        )*
    };
}

records! {
    hc_tree_node_t => hc_tree_node_preencode, hc_tree_node_encode, hc_tree_node_decode, hc_tree_node_destroy;
    hc_head_t => hc_head_preencode, hc_head_encode, hc_head_decode, hc_head_destroy;
    hc_store_head_t => hc_store_head_preencode, hc_store_head_encode, hc_store_head_decode, hc_store_head_destroy;
    hc_store_core_t => hc_store_core_preencode, hc_store_core_encode, hc_store_core_decode, hc_store_core_destroy;
    hc_manifest_t => hc_manifest_preencode, hc_manifest_encode, hc_manifest_decode, hc_manifest_destroy;
}

// Appends the encoding of `value` to `out`.
pub fn encode<T: Record>(value: &T, out: &mut Vec<u8>) -> Result {
    let mut state = compact_state_t::default();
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

// A decoded record, which may borrow from the bytes it was decoded from.
pub struct Decoded<'a, T: Record> {
    record: T,
    bytes: PhantomData<&'a [u8]>,
}

impl<T: Record> Deref for Decoded<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.record
    }
}

impl<T: Record> Drop for Decoded<'_, T> {
    fn drop(&mut self) {
        unsafe { T::DESTROY(&mut self.record) };
    }
}

pub fn decode<T: Record>(bytes: &[u8]) -> Result<Decoded<'_, T>> {
    let mut state = compact_state_t {
        start: 0,
        end: bytes.len(),
        buffer: bytes.as_ptr().cast_mut(),
    };

    let mut decoded = Decoded {
        record: T::default(),
        bytes: PhantomData,
    };

    check(unsafe { T::DECODE(&mut state, &mut decoded.record) })?;

    Ok(decoded)
}
