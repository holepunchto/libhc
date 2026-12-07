const TL_HEAD: u64 = 0;
const TL_CORE_BY_DKEY: u64 = 1;
const TL_CORE: u64 = 3;
const TL_DATA: u64 = 4;

const CORE_AUTH: u64 = 0;
const CORE_SESSIONS: u64 = 1;

const DATA_HEAD: u64 = 0;
const DATA_DEPENDENCY: u64 = 1;
const DATA_HINTS: u64 = 2;
const DATA_BLOCK: u64 = 3;
const DATA_TREE: u64 = 4;
const DATA_MARK: u64 = 8;

#[repr(C)]
pub struct Buf {
    len: usize,
    buffer: *mut u8,
}

#[repr(C)]
pub struct SmallKey {
    buf: Buf,
    data: [u8; 64],
}

struct Encoder {
    data: [u8; 64],
    len: usize,
}

impl Encoder {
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
    fn uint(self, n: u64) -> Self {
        match n {
            0..=0xfb => self.bytes(&[n as u8]),
            0xfc..=0xffff => self.bytes(&[0xfc]).bytes(&(n as u16).to_be_bytes()),
            0x10000..=0xffff_ffff => self.bytes(&[0xfd]).bytes(&(n as u32).to_be_bytes()),
            _ => self.bytes(&[0xfe]).bytes(&n.to_be_bytes()),
        }
    }

    unsafe fn write(self, key: *mut SmallKey) {
        unsafe {
            key.write(SmallKey {
                buf: Buf {
                    len: self.len,
                    buffer: (&raw mut (*key).data).cast(),
                },
                data: self.data,
            })
        };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_store_head(key: *mut SmallKey) {
    unsafe { Encoder::new().uint(TL_HEAD).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_store_core(key: *mut SmallKey, discovery_key: &[u8; 32]) {
    unsafe {
        Encoder::new()
            .uint(TL_CORE_BY_DKEY)
            .bytes(discovery_key)
            .write(key)
    };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_core(key: *mut SmallKey, core_ptr: u64) {
    unsafe { Encoder::new().uint(TL_CORE).uint(core_ptr).write(key) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_data(key: *mut SmallKey, data_ptr: u64) {
    unsafe { Encoder::new().uint(TL_DATA).uint(data_ptr).write(key) };
}

unsafe fn core_subtype(key: *mut SmallKey, core_ptr: u64, subtype: u64) {
    unsafe {
        Encoder::new()
            .uint(TL_CORE)
            .uint(core_ptr)
            .uint(subtype)
            .write(key)
    };
}

unsafe fn data_subtype(key: *mut SmallKey, data_ptr: u64, subtype: u64) {
    unsafe {
        Encoder::new()
            .uint(TL_DATA)
            .uint(data_ptr)
            .uint(subtype)
            .write(key)
    };
}

unsafe fn data_subtype_index(key: *mut SmallKey, data_ptr: u64, subtype: u64, index: u64) {
    unsafe {
        Encoder::new()
            .uint(TL_DATA)
            .uint(data_ptr)
            .uint(subtype)
            .uint(index)
            .write(key)
    };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_auth(key: *mut SmallKey, core_ptr: u64) {
    unsafe { core_subtype(key, core_ptr, CORE_AUTH) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_sessions(key: *mut SmallKey, core_ptr: u64) {
    unsafe { core_subtype(key, core_ptr, CORE_SESSIONS) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_head(key: *mut SmallKey, data_ptr: u64) {
    unsafe { data_subtype(key, data_ptr, DATA_HEAD) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_dependency(key: *mut SmallKey, data_ptr: u64) {
    unsafe { data_subtype(key, data_ptr, DATA_DEPENDENCY) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_hints(key: *mut SmallKey, data_ptr: u64) {
    unsafe { data_subtype(key, data_ptr, DATA_HINTS) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_block(key: *mut SmallKey, data_ptr: u64, index: u64) {
    unsafe { data_subtype_index(key, data_ptr, DATA_BLOCK, index) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_tree(key: *mut SmallKey, data_ptr: u64, index: u64) {
    unsafe { data_subtype_index(key, data_ptr, DATA_TREE, index) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_key_core_mark(key: *mut SmallKey, data_ptr: u64, index: u64) {
    unsafe { data_subtype_index(key, data_ptr, DATA_MARK, index) };
}
