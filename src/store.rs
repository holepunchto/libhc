use std::ffi::{CStr, c_char, c_int};

use crate::bindings::{hc_store_core_t, hc_store_head_t, uv_loop_t};
use crate::crypto::Hash;
use crate::db::{Batch, Db};
use crate::hypercore::Core;
use crate::{Error, Result, keys, schema};

pub struct Store {
    db: Db,
    head: hc_store_head_t,
}

impl Store {
    fn open(path: &CStr, event_loop: *mut uv_loop_t) -> Result<Box<Self>> {
        // Boxed first, as the database must not move once opened.
        let mut store = Box::new(Self {
            db: Db::default(),
            head: hc_store_head_t::default(),
        });

        store.db.open(path, event_loop)?;

        if let Some(value) = store.db.get(keys::store_head())? {
            store.head = schema::decode(&value, |head: &hc_store_head_t| *head)?;
        }

        Ok(store)
    }

    fn create(&mut self, key: &Hash, discovery_key: &Hash) -> Result<Box<Core>> {
        let mut head = self.head;

        let record = hc_store_core_t {
            core_ptr: head.cores,
            data_ptr: head.datas,
        };

        head.cores += 1;
        head.datas += 1;

        let mut batch = Batch::default();
        batch.put(keys::store_head(), &head)?;
        batch.put(keys::store_core(discovery_key), &record)?;
        batch.flush(&self.db)?;

        self.head = head;

        Ok(Box::new(Core::new(
            &self.db,
            record.data_ptr,
            key,
            discovery_key,
        )))
    }

    fn get(&self, key: &Hash, discovery_key: &Hash) -> Result<Box<Core>> {
        let value = self.db.get(keys::store_core(discovery_key))?.ok_or(Error)?;
        let data_ptr = schema::decode(&value, |record: &hc_store_core_t| record.data_ptr)?;

        let mut core = Box::new(Core::new(&self.db, data_ptr, key, discovery_key));
        core.load()?;

        Ok(core)
    }
}

unsafe fn give<T>(out: *mut *mut T, result: Result<Box<T>>) -> c_int {
    match result {
        Ok(value) => {
            unsafe { out.write(Box::into_raw(value)) };
            0
        }
        Err(Error) => -1,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_store_init(
    result: *mut *mut Store,
    path: *const c_char,
    event_loop: *mut uv_loop_t,
) -> c_int {
    if path.is_null() {
        return -1;
    }

    unsafe { give(result, Store::open(CStr::from_ptr(path), event_loop)) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_store_destroy(store: *mut Store) {
    drop(unsafe { Box::from_raw(store) });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_store_create(
    store: &mut Store,
    result: *mut *mut Core,
    key: &Hash,
    discovery_key: &Hash,
) -> c_int {
    unsafe { give(result, store.create(key, discovery_key)) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_store_get(
    store: &mut Store,
    result: *mut *mut Core,
    key: &Hash,
    discovery_key: &Hash,
) -> c_int {
    unsafe { give(result, store.get(key, discovery_key)) }
}
