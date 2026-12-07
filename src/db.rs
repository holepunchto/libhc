use std::ffi::c_int;
use std::ops::Range;

use crate::buffer::Buf;
use crate::keys::{self, Key};
use crate::schema::{self, Head, StoreCore, StoreHead, TreeNode};
use crate::{Result, check, status};

#[repr(C)]
pub struct Db {
    _private: [u8; 0],
}

#[repr(C)]
pub struct DbCore {
    db: *mut Db,
    core_ptr: u64,
    data_ptr: u64,
}

#[repr(C)]
pub struct StoreCoreLookup {
    found: u8,
    record: StoreCore,
}

#[repr(C)]
struct Put {
    key: Buf,
    value: Buf,
}

unsafe extern "C" {
    fn hc__db_write(db: *mut Db, puts: *const Put, len: usize) -> c_int;
    fn hc__db_read(db: *mut Db, keys: *const Buf, values: *mut Buf, len: usize) -> c_int;
    fn hc__db_value_destroy(value: *mut Buf);
}

enum Value {
    Encoded(Range<usize>),
    Borrowed(Buf),
}

struct Batch {
    db: *mut Db,
    entries: Vec<(Key, Value)>,
    bytes: Vec<u8>,
}

impl Batch {
    fn new(db: *mut Db) -> Self {
        Self {
            db,
            entries: Vec::new(),
            bytes: Vec::new(),
        }
    }

    fn reserve(&mut self, additional: usize) -> Result {
        Ok(self.entries.try_reserve(additional)?)
    }

    fn put<T: schema::Encode>(&mut self, key: Key, value: &T) -> Result {
        self.reserve(1)?;
        let range = schema::encode(value, &mut self.bytes)?;
        self.entries.push((key, Value::Encoded(range)));
        Ok(())
    }

    // The bytes of `value` must stay valid until the batch is flushed.
    fn put_borrowed(&mut self, key: Key, value: Buf) -> Result {
        self.reserve(1)?;
        self.entries.push((key, Value::Borrowed(value)));
        Ok(())
    }

    fn flush(&self) -> Result {
        let mut puts = Vec::new();
        puts.try_reserve_exact(self.entries.len())?;
        puts.extend(self.entries.iter().map(|(key, value)| Put {
            key: Buf::new(key.as_bytes()),
            value: match value {
                Value::Encoded(range) => Buf::new(&self.bytes[range.clone()]),
                Value::Borrowed(buf) => *buf,
            },
        }));
        check(unsafe { hc__db_write(self.db, puts.as_ptr(), puts.len()) })
    }
}

enum Target {
    TreeNode(*mut TreeNode),
    StoreHead(*mut StoreHead),
    StoreCore(*mut StoreCoreLookup),
}

impl Target {
    unsafe fn decode(&self, bytes: &[u8]) -> Result {
        match *self {
            Target::TreeNode(result) => unsafe { schema::decode(bytes, result) },
            Target::StoreHead(result) => unsafe { schema::decode(bytes, result) },
            Target::StoreCore(result) => {
                unsafe { schema::decode(bytes, &raw mut (*result).record)? };
                unsafe { (&raw mut (*result).found).write(1) };
                Ok(())
            }
        }
    }
}

struct Reads {
    db: *mut Db,
    entries: Vec<(Key, Target)>,
}

impl Reads {
    fn new(db: *mut Db) -> Self {
        Self {
            db,
            entries: Vec::new(),
        }
    }

    fn get(&mut self, key: Key, target: Target) -> Result {
        self.entries.try_reserve(1)?;
        self.entries.push((key, target));
        Ok(())
    }

    // Values that are missing leave their target untouched.
    fn flush(&self) -> Result {
        let len = self.entries.len();

        let mut keys = Vec::new();
        keys.try_reserve_exact(len)?;
        keys.extend(self.entries.iter().map(|(key, _)| Buf::new(key.as_bytes())));

        let mut values = Vec::new();
        values.try_reserve_exact(len)?;
        values.resize(len, Buf::EMPTY);

        check(unsafe { hc__db_read(self.db, keys.as_ptr(), values.as_mut_ptr(), len) })?;

        let mut result = Ok(());

        for ((_, target), value) in self.entries.iter().zip(&mut values) {
            if value.buffer.is_null() {
                continue;
            }

            if result.is_ok() {
                result = unsafe { target.decode(value.as_slice()) };
            }

            unsafe { hc__db_value_destroy(value) };
        }

        result
    }
}

fn into_raw<T>(value: T) -> *mut T {
    Box::into_raw(Box::new(value))
}

unsafe fn destroy<T>(value: *mut T) {
    drop(unsafe { Box::from_raw(value) });
}

pub struct CoreWrite {
    data_ptr: u64,
    batch: Batch,
}

impl CoreWrite {
    pub fn tree_node(&mut self, node: &TreeNode) -> Result {
        self.batch
            .put(keys::core_tree(self.data_ptr, node.index), node)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_core_write_init(core: &DbCore) -> *mut CoreWrite {
    into_raw(CoreWrite {
        data_ptr: core.data_ptr,
        batch: Batch::new(core.db),
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc__db_core_write_destroy(write: *mut CoreWrite) {
    unsafe { destroy(write) };
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_core_write_reserve(write: &mut CoreWrite, additional: usize) -> c_int {
    status(write.batch.reserve(additional))
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_core_write_head(write: &mut CoreWrite, head: &Head) -> c_int {
    status(write.batch.put(keys::core_head(write.data_ptr), head))
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_core_write_block(write: &mut CoreWrite, index: u64, value: Buf) -> c_int {
    status(
        write
            .batch
            .put_borrowed(keys::core_block(write.data_ptr, index), value),
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_core_write_flush(write: &mut CoreWrite) -> c_int {
    status(write.batch.flush())
}

pub struct CoreRead {
    data_ptr: u64,
    reads: Reads,
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_core_read_init(core: &DbCore) -> *mut CoreRead {
    into_raw(CoreRead {
        data_ptr: core.data_ptr,
        reads: Reads::new(core.db),
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc__db_core_read_destroy(read: *mut CoreRead) {
    unsafe { destroy(read) };
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_core_read_get_tree_node(
    read: &mut CoreRead,
    index: u64,
    result: *mut TreeNode,
) -> c_int {
    status(read.reads.get(
        keys::core_tree(read.data_ptr, index),
        Target::TreeNode(result),
    ))
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_core_read_flush(read: &mut CoreRead) -> c_int {
    status(read.reads.flush())
}

pub struct StoreWrite(Batch);

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_store_write_init(db: *mut Db) -> *mut StoreWrite {
    into_raw(StoreWrite(Batch::new(db)))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc__db_store_write_destroy(write: *mut StoreWrite) {
    unsafe { destroy(write) };
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_store_write_set_head(write: &mut StoreWrite, head: &StoreHead) -> c_int {
    status(write.0.put(keys::store_head(), head))
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_store_write_put_core(
    write: &mut StoreWrite,
    discovery_key: &[u8; 32],
    core_ptr: u64,
    data_ptr: u64,
) -> c_int {
    let record = StoreCore { core_ptr, data_ptr };

    status(write.0.put(keys::store_core(discovery_key), &record))
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_store_write_flush(write: &mut StoreWrite) -> c_int {
    status(write.0.flush())
}

pub struct StoreRead(Reads);

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_store_read_init(db: *mut Db) -> *mut StoreRead {
    into_raw(StoreRead(Reads::new(db)))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc__db_store_read_destroy(read: *mut StoreRead) {
    unsafe { destroy(read) };
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_store_read_get_head(
    read: &mut StoreRead,
    result: *mut StoreHead,
) -> c_int {
    status(read.0.get(keys::store_head(), Target::StoreHead(result)))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc__db_store_read_get_core(
    read: &mut StoreRead,
    discovery_key: &[u8; 32],
    result: *mut StoreCoreLookup,
) -> c_int {
    unsafe { (&raw mut (*result).found).write(0) };

    status(
        read.0
            .get(keys::store_core(discovery_key), Target::StoreCore(result)),
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn hc__db_store_read_flush(read: &mut StoreRead) -> c_int {
    status(read.0.flush())
}
