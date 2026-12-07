use crate::bindings::{hc_crypto_node_t as Node, hc_tree_node_t};
use crate::crypto::{self, Hash};
use crate::{Result, flat_tree};

impl From<&hc_tree_node_t> for Node {
    fn from(node: &hc_tree_node_t) -> Self {
        Self {
            index: node.index,
            size: node.size,
            hash: node.hash,
        }
    }
}

impl From<&Node> for hc_tree_node_t {
    fn from(node: &Node) -> Self {
        Self {
            index: node.index,
            size: node.size,
            hash: node.hash,
        }
    }
}

#[derive(Clone, Default)]
pub struct Tree {
    pub roots: Vec<Node>,
    pub length: u64,
}

impl Tree {
    pub fn hash(&self) -> Hash {
        crypto::tree(&self.roots)
    }

    pub fn byte_length(&self) -> u64 {
        self.roots.iter().map(|root| root.size).sum()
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
