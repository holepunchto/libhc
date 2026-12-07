use crate::bindings::hc_crypto_node_t as Node;
use crate::crypto::{self, Hash};
use crate::{Result, flat_tree};

#[derive(Clone, Default)]
pub struct Tree {
    pub roots: Vec<Node>,
    pub length: u64,
    pub byte_length: u64,
}

impl Tree {
    pub fn hash(&self) -> Hash {
        crypto::tree(&self.roots)
    }

    // Appends a leaf, passing each new node to `write`.
    pub fn append(&mut self, data: &[u8], write: &mut impl FnMut(&Node) -> Result) -> Result {
        let mut index = self.length * 2;

        let leaf = Node {
            index,
            size: data.len() as u64,
            hash: crypto::data(data),
        };

        self.length += 1;
        self.byte_length += leaf.size;
        self.add_root(leaf, write)?;

        while let [.., b, a] = *self.roots {
            if flat_tree::sibling(index) != b.index {
                break;
            }

            index = flat_tree::parent(index);

            let parent = Node {
                index,
                size: a.size + b.size,
                hash: crypto::parent(&a, &b),
            };

            self.roots.truncate(self.roots.len() - 2);
            self.add_root(parent, write)?;
        }

        Ok(())
    }

    fn add_root(&mut self, node: Node, write: &mut impl FnMut(&Node) -> Result) -> Result {
        self.roots.try_reserve(1)?;
        self.roots.push(node);
        write(&node)
    }
}
