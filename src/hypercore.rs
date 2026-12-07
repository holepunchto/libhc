use std::ffi::c_int;
use std::rc::Rc;

use crate::bindings::{hc_buf_t, hc_head_t, hc_tree_node_t};
use crate::crypto::Hash;
use crate::db::{Batch, Db};
use crate::keys::{self, Key};
use crate::merkle_tree::Tree;
use crate::{Error, Result, borrow, flat_tree, schema, status};

pub struct Core {
    db: Rc<Db>,
    data_ptr: u64,
    key: Hash,
    discovery_key: Hash,
    fork: u64,
    tree: Tree,
}

impl Core {
    pub fn new(db: &Rc<Db>, data_ptr: u64, key: &Hash, discovery_key: &Hash) -> Self {
        Self {
            db: db.clone(),
            data_ptr,
            key: *key,
            discovery_key: *discovery_key,
            fork: 0,
            tree: Tree::default(),
        }
    }

    pub fn load(&mut self) -> Result {
        let Some(head) = self.db.get(keys::core_head(self.data_ptr))? else {
            return Ok(());
        };

        let head = schema::decode::<hc_head_t>(&head)?;

        let keys: Vec<Key> = flat_tree::full_roots(head.length * 2)
            .into_iter()
            .map(|index| keys::core_tree(self.data_ptr, index))
            .collect();

        let roots = self
            .db
            .read(&keys)?
            .into_iter()
            .map(|value| Ok((&*schema::decode::<hc_tree_node_t>(&value.ok_or(Error)?)?).into()))
            .collect::<Result<_>>()?;

        self.fork = head.fork;
        self.tree = Tree {
            roots,
            length: head.length,
        };

        Ok(())
    }

    fn append(&mut self, blocks: &[hc_buf_t]) -> Result {
        let data_ptr = self.data_ptr;

        let mut tree = self.tree.clone();
        let mut batch = Batch::default();

        // Each block is written along with its tree nodes, of which there are
        // two per block on average, followed by a single head.
        batch.reserve(3 * blocks.len() + 1)?;

        for block in blocks {
            let block = unsafe { borrow(block.buffer, block.len) };

            batch.put_borrowed(keys::core_block(data_ptr, tree.length), block)?;

            tree.append(block, &mut |node| {
                batch.put(
                    keys::core_tree(data_ptr, node.index),
                    &hc_tree_node_t::from(node),
                )
            })?;
        }

        let head = hc_head_t {
            fork: self.fork,
            length: tree.length,
            root_hash: tree.hash(),
            ..Default::default()
        };

        batch.put(keys::core_head(data_ptr), &head)?;
        batch.flush(&self.db)?;

        self.tree = tree;
        Ok(())
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_core_destroy(core: *mut Core) {
    drop(unsafe { Box::from_raw(core) });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_core_append(
    core: &mut Core,
    buffers: *const hc_buf_t,
    count: usize,
) -> c_int {
    status(core.append(unsafe { borrow(buffers, count) }))
}

#[unsafe(no_mangle)]
pub extern "C" fn hc_core_checkout(core: &mut Core, length: u64) -> c_int {
    core.tree.length = length;
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn hc_core_key(core: &Core) -> *const u8 {
    core.key.as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn hc_core_discovery_key(core: &Core) -> *const u8 {
    core.discovery_key.as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn hc_core_length(core: &Core) -> u64 {
    core.tree.length
}

#[unsafe(no_mangle)]
pub extern "C" fn hc_core_byte_length(core: &Core) -> u64 {
    core.tree.byte_length()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_core_tree_hash(core: &Core, out: *mut Hash) {
    unsafe { out.write(core.tree.hash()) };
}
