//! A bounded store of the cache of the view (VIEW-6, DOC-26): entries under the hash of their input,
//! each with a weight. Past its bound, the store drops the entries that were used the longest time
//! ago, down to three quarters of the bound, so that the entries of the windows that show, which
//! each frame uses, stay.
use std::collections::BTreeMap;

/// Entries with their weight and the tick of their last use.
#[derive(Debug)]
pub(super) struct Lru<V> {
    map: BTreeMap<u64, (V, usize, u64)>,
    weight: usize,
    bound: usize,
    tick: u64,
}

impl<V> Lru<V> {
    /// A store of at most `bound` of weight.
    pub(super) const fn new(bound: usize) -> Self {
        Lru {
            map: BTreeMap::new(),
            weight: 0,
            bound,
            tick: 0,
        }
    }

    pub(super) fn get(&self, key: u64) -> Option<&V> {
        self.map.get(&key).map(|e| &e.0)
    }

    pub(super) fn contains(&self, key: u64) -> bool {
        self.map.contains_key(&key)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// The entry of `key` is used now.
    pub(super) fn touch(&mut self, key: u64) {
        self.tick += 1;
        if let Some(e) = self.map.get_mut(&key) {
            e.2 = self.tick;
        }
    }

    /// `value` of `weight` under `key`, used now; past the bound, the entries used the longest time
    /// ago go.
    pub(super) fn put(&mut self, key: u64, value: V, weight: usize) {
        self.tick += 1;
        if let Some(old) = self.map.insert(key, (value, weight, self.tick)) {
            self.weight -= old.1;
        }
        self.weight += weight;
        if self.weight > self.bound {
            self.evict();
        }
    }

    /// Drop the entries used the longest time ago, down to three quarters of the bound.
    fn evict(&mut self) {
        let mut ages: Vec<(u64, u64, usize)> =
            self.map.iter().map(|(k, e)| (e.2, *k, e.1)).collect();
        ages.sort_unstable();
        for (_, key, weight) in ages {
            if self.weight <= self.bound / 4 * 3 {
                break;
            }
            self.map.remove(&key);
            self.weight -= weight;
        }
    }
}

impl<V> Default for Lru<V> {
    fn default() -> Self {
        Lru::new(usize::MAX)
    }
}
