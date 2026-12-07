use std::cell::UnsafeCell;
use std::ffi::CStr;
use std::ops::{Deref, Range};
use std::ptr;
use std::slice;

use crate::bindings::*;
use crate::keys::Key;
use crate::schema::{self, Encode};
use crate::{Error, Result};

fn slice(bytes: &[u8]) -> rocksdb_slice_t {
    unsafe { rocksdb_slice_init(bytes.as_ptr().cast(), bytes.len()) }
}

// A RocksDB handle along with the `corestore` column family, which holds
// every record.
pub struct Db {
    rocks: UnsafeCell<rocksdb_t>,
    cf: *mut rocksdb_column_family_t,
}

impl Db {
    // Opens the database at `path` synchronously, using the same column family
    // name and tuning as the JS hypercore-storage so the on-disk layout is
    // interoperable. The database must not move once opened.
    pub fn open(&mut self, path: &CStr, event_loop: *mut uv_loop_t) -> Result {
        let mut options = rocksdb_options_t::default();
        unsafe { rocksdb_options_init(&mut options) };
        options.create_if_missing = true;
        options.create_missing_column_families = true;

        // Mirrors createColumnFamily in hypercore-storage/lib/index.js.
        let mut cf_options = rocksdb_column_family_options_t::default();
        unsafe { rocksdb_column_family_options_init(&mut cf_options) };
        cf_options.compaction_style = rocksdb_level_compaction;
        cf_options.enable_blob_files = true;
        cf_options.min_blob_size = 4096;
        cf_options.blob_file_size = 256 * 1024 * 1024;
        cf_options.enable_blob_garbage_collection = true;
        cf_options.block_size = 8 * 1024;
        cf_options.cache_index_and_filter_blocks = true;
        cf_options.format_version = 6;

        let descriptors = unsafe {
            [
                rocksdb_column_family_descriptor(c"default".as_ptr(), ptr::null()),
                rocksdb_column_family_descriptor(c"corestore".as_ptr(), &cf_options),
            ]
        };
        let mut handles = [ptr::null_mut(); 2];

        let mut req = rocksdb_open_t::default();

        let status = unsafe {
            rocksdb_open(
                event_loop,
                self.rocks.get(),
                &mut req,
                path.as_ptr(),
                &options,
                descriptors.as_ptr(),
                handles.as_mut_ptr(),
                handles.len(),
                None,
                None,
            )
        };

        let failed = status < 0 || !req.error.is_null();
        unsafe { rocksdb_open_cleanup(&mut req) };

        if failed {
            return Err(Error);
        }

        // Every existing column family must be opened, but only `corestore`
        // is used. Destroying a handle leaves its data alone.
        unsafe { rocksdb_column_family_destroy(self.rocks.get(), handles[0]) };
        self.cf = handles[1];

        Ok(())
    }

    fn write(&self, mut writes: Vec<rocksdb_write_t>) -> Result {
        if writes.is_empty() {
            return Ok(());
        }

        let mut req = rocksdb_write_batch_t::default();

        let status = unsafe {
            rocksdb_write(
                self.rocks.get(),
                &mut req,
                writes.as_mut_ptr(),
                writes.len(),
                ptr::null(),
                None,
            )
        };

        let failed = status < 0 || !req.error.is_null();
        unsafe { rocksdb_write_cleanup(&mut req) };

        if failed { Err(Error) } else { Ok(()) }
    }

    // Reads the value of each key, or None if it is missing.
    pub fn read(&self, keys: &[Key]) -> Result<Vec<Option<Value>>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }

        let mut reads = Vec::new();
        reads.try_reserve_exact(keys.len())?;
        reads.extend(keys.iter().map(|key| {
            let mut read = rocksdb_read_t {
                type_: rocksdb_get,
                column_family: self.cf,
                ..Default::default()
            };

            read.__bindgen_anon_1.__bindgen_anon_1.key = slice(key.as_bytes());
            read
        }));

        let mut req = rocksdb_read_batch_t::default();

        let status = unsafe {
            rocksdb_read(
                self.rocks.get(),
                &mut req,
                reads.as_mut_ptr(),
                reads.len(),
                ptr::null(),
                None,
            )
        };

        let failed = status < 0
            || (!req.errors.is_null()
                && unsafe { slice::from_raw_parts(req.errors, reads.len()) }
                    .iter()
                    .any(|error| !error.is_null()));

        unsafe { rocksdb_read_cleanup(&mut req) };

        // Values are taken even on failure so that they are all released.
        let values: Vec<_> = reads
            .into_iter()
            .map(|read| {
                let value = unsafe { read.__bindgen_anon_1.__bindgen_anon_1.value };
                (!value.data.is_null()).then(|| Value(value))
            })
            .collect();

        if failed { Err(Error) } else { Ok(values) }
    }

    pub fn get(&self, key: Key) -> Result<Option<Value>> {
        Ok(self.read(&[key])?.pop().flatten())
    }
}

impl Default for Db {
    fn default() -> Self {
        Self {
            rocks: UnsafeCell::new(rocksdb_t::default()),
            cf: ptr::null_mut(),
        }
    }
}

impl Drop for Db {
    fn drop(&mut self) {
        if self.cf.is_null() {
            return;
        }

        unsafe { rocksdb_column_family_destroy(self.rocks.get(), self.cf) };

        let mut req = rocksdb_close_t::default();
        unsafe {
            rocksdb_close(self.rocks.get(), &mut req, None, None);
            rocksdb_close_cleanup(&mut req);
        }
    }
}

// A value allocated by librocksdb, which on Windows may use a heap of its own,
// so it is also released by librocksdb.
pub struct Value(rocksdb_slice_t);

impl Deref for Value {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        unsafe { slice::from_raw_parts(self.0.data.cast(), self.0.len) }
    }
}

impl Drop for Value {
    fn drop(&mut self) {
        unsafe { rocksdb_slice_destroy(&mut self.0) };
    }
}

enum Entry<'a> {
    Encoded(Range<usize>),
    Borrowed(&'a [u8]),
}

// Puts that are written to the database at once.
#[derive(Default)]
pub struct Batch<'a> {
    entries: Vec<(Key, Entry<'a>)>,
    bytes: Vec<u8>,
}

impl<'a> Batch<'a> {
    pub fn reserve(&mut self, additional: usize) -> Result {
        Ok(self.entries.try_reserve(additional)?)
    }

    pub fn put<T: Encode>(&mut self, key: Key, value: &T) -> Result {
        self.reserve(1)?;

        let start = self.bytes.len();
        schema::encode(value, &mut self.bytes)?;

        self.entries
            .push((key, Entry::Encoded(start..self.bytes.len())));
        Ok(())
    }

    pub fn put_borrowed(&mut self, key: Key, value: &'a [u8]) -> Result {
        self.reserve(1)?;
        self.entries.push((key, Entry::Borrowed(value)));
        Ok(())
    }

    pub fn flush(&self, db: &Db) -> Result {
        let mut writes = Vec::new();
        writes.try_reserve_exact(self.entries.len())?;
        writes.extend(self.entries.iter().map(|(key, entry)| {
            let value = match entry {
                Entry::Encoded(range) => &self.bytes[range.clone()],
                Entry::Borrowed(bytes) => bytes,
            };

            let mut write = rocksdb_write_t {
                type_: rocksdb_put,
                column_family: db.cf,
                ..Default::default()
            };

            write.__bindgen_anon_1.__bindgen_anon_1.key = slice(key.as_bytes());
            write.__bindgen_anon_1.__bindgen_anon_1.value = slice(value);
            write
        }));

        db.write(writes)
    }
}
