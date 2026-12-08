//! A tiny bounded map for baked decoded images.
//!
//! Profile banners and faded profile artwork are decoded once and kept as
//! `RenderImage`s. Without a bound, every profile visited in a session stays
//! resident, which adds up to tens of MiB of decoded bitmaps. This keeps the
//! working set small and drops the least recently used entries instead.

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

pub(crate) struct ImageLru<K, V> {
    map: HashMap<K, V>,
    order: VecDeque<K>,
    cap: usize,
}

impl<K: Hash + Eq + Clone, V> ImageLru<K, V> {
    pub(crate) fn new(cap: usize) -> Self {
        Self { map: HashMap::new(), order: VecDeque::new(), cap: cap.max(1) }
    }

    pub(crate) fn get(&mut self, key: &K) -> Option<&V> {
        if self.map.contains_key(key) {
            self.touch(key);
        }
        self.map.get(key)
    }

    /// Inserts a value and returns the entries it displaced (a replaced value
    /// or the least recently used ones), so the caller can release their GPU
    /// textures with `cx.drop_image`.
    pub(crate) fn insert(&mut self, key: K, value: V) -> Vec<V> {
        let mut removed = Vec::new();
        if let Some(old) = self.map.insert(key.clone(), value) {
            removed.push(old);
            self.touch(&key);
        } else {
            self.order.push_back(key);
            while self.map.len() > self.cap {
                let Some(old) = self.order.pop_front() else { break };
                if let Some(value) = self.map.remove(&old) {
                    removed.push(value);
                }
            }
        }
        removed
    }

    fn touch(&mut self, key: &K) {
        if let Some(pos) = self.order.iter().position(|k| k == key) {
            let key = self.order.remove(pos).expect("index came from this deque");
            self.order.push_back(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_the_oldest_entry_past_the_cap() {
        let mut cache = ImageLru::new(2);
        cache.insert("a", 1);
        cache.insert("b", 2);
        assert_eq!(cache.insert("c", 3), vec![1], "the caller gets the evicted value back");
        assert_eq!(cache.get(&"a"), None);
        assert_eq!(cache.get(&"b"), Some(&2));
        assert_eq!(cache.get(&"c"), Some(&3));
    }

    #[test]
    fn reading_an_entry_keeps_it_alive() {
        let mut cache = ImageLru::new(2);
        cache.insert("a", 1);
        cache.insert("b", 2);
        assert_eq!(cache.get(&"a"), Some(&1));
        cache.insert("c", 3);
        assert_eq!(cache.get(&"a"), Some(&1));
        assert_eq!(cache.get(&"b"), None);
    }

    #[test]
    fn replacing_a_value_does_not_grow_the_order() {
        let mut cache = ImageLru::new(2);
        cache.insert("a", 1);
        assert_eq!(cache.insert("a", 2), vec![1], "the replaced value comes back");
        cache.insert("b", 3);
        assert_eq!(cache.order.len(), 2);
        assert_eq!(cache.get(&"a"), Some(&2));
    }
}
