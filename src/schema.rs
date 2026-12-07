use std::ffi::c_int;
use std::ops::Range;
use std::ptr;

use crate::{Result, check};

#[repr(C)]
pub struct State {
    start: usize,
    end: usize,
    buffer: *mut u8,
}

pub type TreeNode = crate::crypto::Node;

#[repr(C)]
pub struct Head {
    _private: [u8; 0],
}

#[repr(C)]
pub struct StoreHead {
    _private: [u8; 0],
}

#[repr(C)]
#[derive(Default)]
pub struct StoreCore {
    pub core_ptr: u64,
    pub data_ptr: u64,
}

unsafe extern "C" {
    fn hc_tree_node_preencode(state: *mut State, value: *const TreeNode) -> c_int;
    fn hc_tree_node_encode(state: *mut State, value: *const TreeNode) -> c_int;
    fn hc_tree_node_decode(state: *mut State, result: *mut TreeNode) -> c_int;

    fn hc_head_preencode(state: *mut State, value: *const Head) -> c_int;
    fn hc_head_encode(state: *mut State, value: *const Head) -> c_int;

    fn hc_store_head_preencode(state: *mut State, value: *const StoreHead) -> c_int;
    fn hc_store_head_encode(state: *mut State, value: *const StoreHead) -> c_int;
    fn hc_store_head_decode(state: *mut State, result: *mut StoreHead) -> c_int;

    fn hc_store_core_preencode(state: *mut State, value: *const StoreCore) -> c_int;
    fn hc_store_core_encode(state: *mut State, value: *const StoreCore) -> c_int;
    fn hc_store_core_decode(state: *mut State, result: *mut StoreCore) -> c_int;
}

type Encoder<T> = unsafe extern "C" fn(*mut State, *const T) -> c_int;
type Decoder<T> = unsafe extern "C" fn(*mut State, *mut T) -> c_int;

pub trait Encode: Sized {
    const PREENCODE: Encoder<Self>;
    const ENCODE: Encoder<Self>;
}

pub trait Decode: Sized {
    const DECODE: Decoder<Self>;
}

impl Encode for TreeNode {
    const PREENCODE: Encoder<Self> = hc_tree_node_preencode;
    const ENCODE: Encoder<Self> = hc_tree_node_encode;
}

impl Decode for TreeNode {
    const DECODE: Decoder<Self> = hc_tree_node_decode;
}

impl Encode for Head {
    const PREENCODE: Encoder<Self> = hc_head_preencode;
    const ENCODE: Encoder<Self> = hc_head_encode;
}

impl Encode for StoreHead {
    const PREENCODE: Encoder<Self> = hc_store_head_preencode;
    const ENCODE: Encoder<Self> = hc_store_head_encode;
}

impl Decode for StoreHead {
    const DECODE: Decoder<Self> = hc_store_head_decode;
}

impl Encode for StoreCore {
    const PREENCODE: Encoder<Self> = hc_store_core_preencode;
    const ENCODE: Encoder<Self> = hc_store_core_encode;
}

impl Decode for StoreCore {
    const DECODE: Decoder<Self> = hc_store_core_decode;
}

// Appends the encoding of `value` to `out` and returns where it was written.
pub fn encode<T: Encode>(value: &T, out: &mut Vec<u8>) -> Result<Range<usize>> {
    let mut state = State {
        start: 0,
        end: 0,
        buffer: ptr::null_mut(),
    };
    check(unsafe { T::PREENCODE(&mut state, value) })?;

    let start = out.len();
    out.try_reserve(state.end)?;
    out.resize(start + state.end, 0);

    let mut state = State {
        start,
        end: out.len(),
        buffer: out.as_mut_ptr(),
    };

    if let Err(err) = check(unsafe { T::ENCODE(&mut state, value) }) {
        out.truncate(start);
        return Err(err);
    }

    Ok(start..out.len())
}

pub unsafe fn decode<T: Decode>(bytes: &[u8], result: *mut T) -> Result {
    let mut state = State {
        start: 0,
        end: bytes.len(),
        buffer: bytes.as_ptr().cast_mut(),
    };

    check(unsafe { T::DECODE(&mut state, result) })
}
