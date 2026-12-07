use std::ffi::c_int;

use crate::array::Array;
use crate::buffer::Buf;
use crate::crypto::{self, Node};
use crate::db::CoreWrite;
use crate::{Error, Result, borrow, flat_tree, status};

const MAX_ROOTS: usize = 64;

// Mirrors hc_merkle_tree_t.
#[repr(C)]
pub struct Tree {
    roots: Array<Node>,
    length: u64,
    byte_length: u64,
}

impl Tree {
    fn add_root(&mut self, write: &mut CoreWrite, node: Node) -> Result {
        if self.roots.as_slice().len() >= MAX_ROOTS {
            return Err(Error);
        }

        self.roots.push(node)?;
        write.tree_node(&node)
    }

    fn append(&mut self, write: &mut CoreWrite, data: &[u8]) -> Result {
        let mut index = self.length * 2;

        let leaf = Node {
            index,
            size: data.len() as u64,
            hash: crypto::data(data),
        };

        self.length += 1;
        self.byte_length += leaf.size;
        self.add_root(write, leaf)?;

        while let [.., b, a] = *self.roots.as_slice() {
            if flat_tree::sibling(index) != b.index {
                break;
            }

            index = flat_tree::parent(index);

            let parent = Node {
                index,
                size: a.size + b.size,
                hash: crypto::parent(&a, &b),
            };

            self.roots.truncate(self.roots.as_slice().len() - 2);
            self.add_root(write, parent)?;
        }

        Ok(())
    }
}

fn append(tree: &mut Tree, write: &mut CoreWrite, buffers: &[Buf]) -> Result {
    for buffer in buffers {
        tree.append(write, unsafe { buffer.as_slice() })?;
    }

    Ok(())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_merkle_tree_append(
    tree: &mut Tree,
    write: &mut CoreWrite,
    buffers: *const Buf,
    count: usize,
) -> c_int {
    status(append(tree, write, unsafe { borrow(buffers, count) }))
}
