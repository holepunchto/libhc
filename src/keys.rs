use crate::bindings::{hc_small_key_t as SmallKey, *};
use crate::crypto::Hash;

pub struct Key {
    data: [u8; 64],
    len: usize,
}

impl Key {
    fn new() -> Self {
        Self {
            data: [0; 64],
            len: 0,
        }
    }

    fn bytes(mut self, bytes: &[u8]) -> Self {
        self.data[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        self
    }

    // Encodes a lexkey uint, which sorts in the same order as the integer.
    fn uint(self, n: impl Into<u64>) -> Self {
        let n = n.into();

        match n {
            0..=0xfb => self.bytes(&[n as u8]),
            0xfc..=0xffff => self.bytes(&[0xfc]).bytes(&(n as u16).to_be_bytes()),
            0x10000..=0xffff_ffff => self.bytes(&[0xfd]).bytes(&(n as u32).to_be_bytes()),
            _ => self.bytes(&[0xfe]).bytes(&n.to_be_bytes()),
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.data[..self.len]
    }

    unsafe fn write(self, key: *mut SmallKey) {
        unsafe {
            key.write(SmallKey {
                buf: hc_buf_t {
                    len: self.len,
                    buffer: (&raw mut (*key).data).cast(),
                },
                data: self.data,
            })
        };
    }
}

pub fn store_head() -> Key {
    Key::new().uint(HC_KEY_TL_HEAD)
}

pub fn store_core(discovery_key: &Hash) -> Key {
    Key::new().uint(HC_KEY_TL_CORE_BY_DKEY).bytes(discovery_key)
}

fn core(core_ptr: u64) -> Key {
    Key::new().uint(HC_KEY_TL_CORE).uint(core_ptr)
}

fn data(data_ptr: u64) -> Key {
    Key::new().uint(HC_KEY_TL_DATA).uint(data_ptr)
}

pub fn core_head(data_ptr: u64) -> Key {
    data(data_ptr).uint(HC_KEY_DATA_HEAD)
}

pub fn core_block(data_ptr: u64, index: u64) -> Key {
    data(data_ptr).uint(HC_KEY_DATA_BLOCK).uint(index)
}

pub fn core_tree(data_ptr: u64, index: u64) -> Key {
    data(data_ptr).uint(HC_KEY_DATA_TREE).uint(index)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_store_head(key: *mut SmallKey) {
    unsafe { store_head().write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_store_core(key: *mut SmallKey, discovery_key: &Hash) {
    unsafe { store_core(discovery_key).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_core(key: *mut SmallKey, core_ptr: u64) {
    unsafe { core(core_ptr).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_data(key: *mut SmallKey, data_ptr: u64) {
    unsafe { data(data_ptr).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_auth(key: *mut SmallKey, core_ptr: u64) {
    unsafe { core(core_ptr).uint(HC_KEY_CORE_AUTH).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_sessions(key: *mut SmallKey, core_ptr: u64) {
    unsafe { core(core_ptr).uint(HC_KEY_CORE_SESSIONS).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_head(key: *mut SmallKey, data_ptr: u64) {
    unsafe { core_head(data_ptr).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_dependency(key: *mut SmallKey, data_ptr: u64) {
    unsafe { data(data_ptr).uint(HC_KEY_DATA_DEPENDENCY).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_hints(key: *mut SmallKey, data_ptr: u64) {
    unsafe { data(data_ptr).uint(HC_KEY_DATA_HINTS).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_block(key: *mut SmallKey, data_ptr: u64, index: u64) {
    unsafe { core_block(data_ptr, index).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_tree(key: *mut SmallKey, data_ptr: u64, index: u64) {
    unsafe { core_tree(data_ptr, index).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_mark(key: *mut SmallKey, data_ptr: u64, index: u64) {
    unsafe { data(data_ptr).uint(HC_KEY_DATA_MARK).uint(index).write(key) };
}
