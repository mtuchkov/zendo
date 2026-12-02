//! The blocks of earlier texts that the model keeps within a limit of memory, so that a structure
//! that comes back finds its blocks with no render (DOC-26): a fence opened and closed again.
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};

/// The rows that the store keeps at least, whatever the size of the document.
const MIN_ROWS: usize = 1024;

/// A block that the store can keep: its rows count toward the limit.
pub(super) trait Spared {
    fn rows(&self) -> usize;
}

/// The blocks under a hash of their identity, the oldest first.
#[derive(Clone, Debug)]
pub(super) struct Spare<B> {
    blocks: HashMap<u64, (u64, B)>,
    order: VecDeque<(u64, u64)>,
    rows: usize,
    put: u64,
}

impl<B> Default for Spare<B> {
    fn default() -> Self {
        Spare { blocks: HashMap::new(), order: VecDeque::new(), rows: 0, put: 0 }
    }
}

/// The hash of the identity of a block.
pub(super) fn hash_of<K: Hash>(key: &K) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut h);
    h.finish()
}

impl<B: Spared> Spare<B> {
    /// Keep the block `block` under the hash `hash` of its identity.
    pub(super) fn put(&mut self, hash: u64, block: B) {
        self.put += 1;
        self.rows += block.rows();
        if let Some((_, old)) = self.blocks.insert(hash, (self.put, block)) {
            self.rows -= old.rows();
        }
        self.order.push_back((hash, self.put));
    }

    /// The block under the hash `hash`, out of the store, when it is `same`: a hash can be the
    /// one of another block.
    pub(super) fn take(&mut self, hash: u64, same: impl Fn(&B) -> bool) -> Option<B> {
        if !self.blocks.get(&hash).is_some_and(|(_, b)| same(b)) {
            return None;
        }
        let (_, block) = self.blocks.remove(&hash)?;
        self.rows -= block.rows();
        Some(block)
    }

    /// The oldest blocks go until the rest has at most twice the rows of the document `rows`.
    pub(super) fn trim(&mut self, rows: usize) {
        let max = (2 * rows).max(MIN_ROWS);
        while self.rows > max
            && let Some((hash, put)) = self.order.pop_front()
        {
            if self.blocks.get(&hash).is_some_and(|(p, _)| *p == put) {
                let (_, block) = self.blocks.remove(&hash).expect("the block is there");
                self.rows -= block.rows();
            }
        }
        // The places of the blocks that went out of the store another way.
        if self.order.len() > 2 * self.blocks.len() + 64 {
            let blocks = &self.blocks;
            self.order.retain(|(hash, put)| blocks.get(hash).is_some_and(|(p, _)| p == put));
        }
    }

    /// The rows of the blocks that the store keeps.
    #[cfg(test)]
    pub(super) fn rows(&self) -> usize {
        self.rows
    }
}
