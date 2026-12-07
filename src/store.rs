use std::ffi::{CStr, c_char, c_int};
use std::rc::Rc;

use crate::bindings::{hc_store_core_t, hc_store_head_t, uv_loop_t};
use crate::crypto::Hash;
use crate::db::{Batch, Db};
use crate::hypercore::Core;
use crate::{Error, Result, keys, output, schema};

pub struct Store {
    db: Rc<Db>,
    head: hc_store_head_t,
}

impl Store {
    fn open(path: &CStr, event_loop: *mut uv_loop_t) -> Result<Self> {
        let db = Db::open(path, event_loop)?;

        let head = match db.get(keys::store_head())? {
            Some(value) => *schema::decode::<hc_store_head_t>(&value)?,
            None => hc_store_head_t::default(),
        };

        Ok(Self {
            db: Rc::new(db),
            head,
        })
    }

    fn create(&mut self, key: &Hash, discovery_key: &Hash) -> Result<Core> {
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

        Ok(Core::new(&self.db, record.data_ptr, key, discovery_key))
    }

    fn get(&self, key: &Hash, discovery_key: &Hash) -> Result<Core> {
        let value = self.db.get(keys::store_core(discovery_key))?.ok_or(Error)?;
        let record = *schema::decode::<hc_store_core_t>(&value)?;

        let mut core = Core::new(&self.db, record.data_ptr, key, discovery_key);
        core.load()?;

        Ok(core)
    }
}

fn boxed<T>(result: Result<T>) -> Result<*mut T> {
    result.map(|value| Box::into_raw(Box::new(value)))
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

    unsafe { output(result, boxed(Store::open(CStr::from_ptr(path), event_loop))) }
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
    unsafe { output(result, boxed(store.create(key, discovery_key))) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_store_get(
    store: &mut Store,
    result: *mut *mut Core,
    key: &Hash,
    discovery_key: &Hash,
) -> c_int {
    unsafe { output(result, boxed(store.get(key, discovery_key))) }
}
