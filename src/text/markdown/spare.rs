//! The blocks of earlier texts that the model keeps within a limit of memory, so that a structure
//! that comes back finds its blocks with no render (DOC-26): a fence opened and closed again. Equal
//! blocks, such as the same line of code in the same state in many places, each keep their place.
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};

/// The rows that the store keeps at least, whatever the size of the document.
const MIN_ROWS: usize = 1024;

/// A block that the store can keep: its rows count toward the limit.
pub(super) trait Spared {
    fn rows(&self) -> usize;
}

/// The blocks under a hash of their identity, each with the number of its put, and the order of
/// the puts, the oldest first.
#[derive(Clone, Debug)]
pub(super) struct Spare<B> {
    blocks: HashMap<u64, Vec<(u64, B)>>,
    order: VecDeque<(u64, u64)>,
    /// The rows and the number of the blocks in the store, and the number of the last put.
    rows: usize,
    held: usize,
    put: u64,
}

impl<B> Default for Spare<B> {
    fn default() -> Self {
        Spare {
            blocks: HashMap::new(),
            order: VecDeque::new(),
            rows: 0,
            held: 0,
            put: 0,
        }
    }
}

/// The hash of the identity of a block.
pub(super) fn hash_of<K: Hash>(key: &K) -> u64 {
    let mut h = DefaultHasher::new();
    key.hash(&mut h);
    h.finish()
}

impl<B: Spared> Spare<B> {
    /// Keep the block `block` under the hash `hash` of its identity.
    pub(super) fn put(&mut self, hash: u64, block: B) {
        self.put += 1;
        (self.rows, self.held) = (self.rows + block.rows(), self.held + 1);
        self.blocks.entry(hash).or_default().push((self.put, block));
        self.order.push_back((hash, self.put));
    }

    /// The block under the hash `hash`, out of the store, when it is `same`: a hash can be the
    /// one of another block. Of equal blocks, the one put last.
    pub(super) fn take(&mut self, hash: u64, same: impl Fn(&B) -> bool) -> Option<B> {
        let found = self.blocks.get_mut(&hash)?;
        let k = found.iter().rposition(|(_, b)| same(b))?;
        let (_, block) = found.remove(k);
        if found.is_empty() {
            self.blocks.remove(&hash);
        }
        (self.rows, self.held) = (self.rows - block.rows(), self.held - 1);
        Some(block)
    }

    /// The block of the put `put` under the hash `hash` out of the store, when it is there.
    fn drop_put(&mut self, hash: u64, put: u64) {
        let Some(found) = self.blocks.get_mut(&hash) else {
            return;
        };
        let Some(k) = found.iter().position(|(p, _)| *p == put) else {
            return;
        };
        let (_, block) = found.remove(k);
        if found.is_empty() {
            self.blocks.remove(&hash);
        }
        (self.rows, self.held) = (self.rows - block.rows(), self.held - 1);
    }

    /// The oldest blocks go until the rest has at most twice the rows of the document `rows`.
    pub(super) fn trim(&mut self, rows: usize) {
        let max = (2 * rows).max(MIN_ROWS);
        while self.rows > max
            && let Some((hash, put)) = self.order.pop_front()
        {
            self.drop_put(hash, put);
        }
        // The places of the blocks that went out of the store another way.
        if self.order.len() > 2 * self.held + 64 {
            let blocks = &self.blocks;
            self.order.retain(|(hash, put)| {
                blocks
                    .get(hash)
                    .is_some_and(|found| found.iter().any(|(p, _)| p == put))
            });
        }
    }

    /// The rows of the blocks that the store keeps.
    #[cfg(test)]
    pub(super) fn rows(&self) -> usize {
        self.rows
    }
}
