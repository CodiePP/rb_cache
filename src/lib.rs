use std::collections::HashMap;
use std::hash::Hash;

/// A fixed-size ring buffer cache with LRU eviction policy.
///
/// When the cache is full and a new item is inserted, the least recently used
/// item is evicted. `insert`, `get` and `get_mut` count as use;
/// `contains_key` and `iter` do not.
pub struct RingBufferCache<K, V> {
    /// Maximum capacity of the cache
    capacity: usize,
    /// Index into `nodes` for each key
    map: HashMap<K, usize>,
    /// Entries, linked into a ring from most to least recently used.
    /// Single entries are never removed, so there are no holes.
    nodes: Vec<Node<K, V>>,
    /// Most recently used entry (0 when empty); its `prev` is the least recently used
    head: usize,
}

struct Node<K, V> {
    key: K,
    value: V,
    prev: usize,
    next: usize,
}

impl<K, V> RingBufferCache<K, V>
where
    K: Eq + Hash + Clone,
{
    /// Creates a new RingBufferCache with the specified capacity.
    ///
    /// # Panics
    /// Panics if capacity is 0.
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "Capacity must be greater than 0");

        Self {
            capacity,
            map: HashMap::with_capacity(capacity),
            nodes: Vec::with_capacity(capacity),
            head: 0,
        }
    }

    /// Inserts a key-value pair into the cache.
    ///
    /// If the cache is at capacity, evicts the least recently used entry.
    /// If the key already exists, updates its value.
    ///
    /// Returns the evicted key-value pair if eviction occurred.
    pub fn insert(&mut self, key: K, value: V) -> Option<(K, V)> {
        if let Some(&i) = self.map.get(&key) {
            self.nodes[i].value = value;
            self.touch(i);
            return None;
        }

        if self.nodes.len() < self.capacity {
            let i = self.nodes.len();
            self.nodes.push(Node {
                key: key.clone(),
                value,
                prev: i,
                next: i,
            });
            self.link_before_head(i);
            self.head = i;
            self.map.insert(key, i);
            return None;
        }

        // Full: reuse the least recently used slot. It already sits just before
        // the head, so moving the head onto it needs no relinking.
        let i = self.nodes[self.head].prev;
        let node = &mut self.nodes[i];
        let old_key = std::mem::replace(&mut node.key, key.clone());
        let old_value = std::mem::replace(&mut node.value, value);
        self.head = i;
        self.map.remove(&old_key);
        self.map.insert(key, i);

        Some((old_key, old_value))
    }

    /// Gets a reference to the value and marks the entry as most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        self.get_mut(key).map(|value| &*value)
    }

    /// Gets a mutable reference to the value and marks the entry as most recently used.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let i = *self.map.get(key)?;
        self.touch(i);
        Some(&mut self.nodes[i].value)
    }

    /// Checks if the cache contains the specified key.
    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    /// Returns the number of elements in the cache.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns true if the cache is empty.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Returns the maximum capacity of the cache.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Clears all entries from the cache.
    pub fn clear(&mut self) {
        self.map.clear();
        self.nodes.clear();
        self.head = 0;
    }

    /// Returns an iterator over the cache entries, in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.nodes.iter().map(|node| (&node.key, &node.value))
    }

    /// Moves entry `i` to the most recently used position.
    fn touch(&mut self, i: usize) {
        if i == self.head {
            return;
        }
        let Node { prev, next, .. } = self.nodes[i];
        self.nodes[prev].next = next;
        self.nodes[next].prev = prev;
        self.link_before_head(i);
        self.head = i;
    }

    /// Links the detached entry `i` into the ring, just before the head.
    fn link_before_head(&mut self, i: usize) {
        let head = self.head;
        let tail = self.nodes[head].prev;
        self.nodes[i].prev = tail;
        self.nodes[i].next = head;
        self.nodes[tail].next = i;
        self.nodes[head].prev = i;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_cache() {
        let cache: RingBufferCache<i32, String> = RingBufferCache::new(5);
        assert_eq!(cache.capacity(), 5);
        assert_eq!(cache.len(), 0);
        assert!(cache.is_empty());
    }

    #[test]
    #[should_panic(expected = "Capacity must be greater than 0")]
    fn test_zero_capacity_panics() {
        let _cache: RingBufferCache<i32, i32> = RingBufferCache::new(0);
    }

    #[test]
    fn test_basic_insert_and_get() {
        let mut cache = RingBufferCache::new(3);

        cache.insert(1, "one");
        cache.insert(2, "two");
        cache.insert(3, "three");

        assert_eq!(cache.len(), 3);
        assert_eq!(cache.get(&1), Some(&"one"));
        assert_eq!(cache.get(&2), Some(&"two"));
        assert_eq!(cache.get(&3), Some(&"three"));
    }

    #[test]
    fn test_eviction() {
        let mut cache = RingBufferCache::new(3);

        cache.insert(1, "one");
        cache.insert(2, "two");
        cache.insert(3, "three");

        // This should evict key 1
        let evicted = cache.insert(4, "four");

        assert_eq!(evicted, Some((1, "one")));
        assert_eq!(cache.len(), 3);
        assert_eq!(cache.get(&1), None);
        assert_eq!(cache.get(&4), Some(&"four"));
    }

    #[test]
    fn test_update_existing_key() {
        let mut cache = RingBufferCache::new(3);

        cache.insert(1, "one");
        cache.insert(2, "two");

        // Update existing key
        let evicted = cache.insert(1, "ONE");

        assert_eq!(evicted, None);
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(&1), Some(&"ONE"));
    }

    #[test]
    fn test_multiple_evictions() {
        let mut cache = RingBufferCache::new(2);

        cache.insert(1, 100);
        cache.insert(2, 200);

        let evicted1 = cache.insert(3, 300);
        assert_eq!(evicted1, Some((1, 100)));

        let evicted2 = cache.insert(4, 400);
        assert_eq!(evicted2, Some((2, 200)));

        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(&3), Some(&300));
        assert_eq!(cache.get(&4), Some(&400));
    }

    #[test]
    fn test_contains_key() {
        let mut cache = RingBufferCache::new(3);

        cache.insert("key1", 1);
        cache.insert("key2", 2);

        assert!(cache.contains_key(&"key1"));
        assert!(cache.contains_key(&"key2"));
        assert!(!cache.contains_key(&"key3"));
    }

    #[test]
    fn test_get_mut() {
        let mut cache = RingBufferCache::new(3);

        cache.insert(1, vec![1, 2, 3]);

        if let Some(v) = cache.get_mut(&1) {
            v.push(4);
        }

        assert_eq!(cache.get(&1), Some(&vec![1, 2, 3, 4]));
    }

    #[test]
    fn test_clear() {
        let mut cache = RingBufferCache::new(3);

        cache.insert(1, "one");
        cache.insert(2, "two");
        cache.insert(3, "three");

        cache.clear();

        assert_eq!(cache.len(), 0);
        assert!(cache.is_empty());
        assert_eq!(cache.get(&1), None);
    }

    #[test]
    fn test_with_string_keys_and_values() {
        let mut cache = RingBufferCache::new(2);

        cache.insert(String::from("hello"), String::from("world"));
        cache.insert(String::from("foo"), String::from("bar"));

        assert_eq!(
            cache.get(&String::from("hello")),
            Some(&String::from("world"))
        );

        cache.insert(String::from("baz"), String::from("qux"));

        // "hello" was just read, so "foo" is the one evicted
        assert_eq!(cache.get(&String::from("foo")), None);
        assert_eq!(cache.get(&String::from("baz")), Some(&String::from("qux")));
    }

    #[test]
    fn test_get_protects_from_eviction() {
        let mut cache = RingBufferCache::new(2);

        cache.insert(1, "one");
        cache.insert(2, "two");
        cache.get(&1);

        assert_eq!(cache.insert(3, "three"), Some((2, "two")));
    }

    #[test]
    fn test_against_simple_model() {
        for capacity in 1..=4 {
            let mut cache = RingBufferCache::new(capacity);
            // Most recently used first
            let mut model: Vec<(u32, u32)> = Vec::new();
            let mut seed = 1u32;

            for step in 0..5_000 {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                let key = (seed >> 16) % 7;
                let found = model.iter().position(|&(k, _)| k == key);

                match (seed >> 24) % 16 {
                    0 => {
                        cache.clear();
                        model.clear();
                    }
                    1..=2 => assert_eq!(cache.contains_key(&key), found.is_some()),
                    3..=8 => {
                        let expected = found.map(|i| {
                            let entry = model.remove(i);
                            model.insert(0, entry);
                            entry.1
                        });
                        assert_eq!(cache.get(&key).copied(), expected);
                    }
                    _ => {
                        let evicted = match found {
                            Some(i) => {
                                model.remove(i);
                                None
                            }
                            None if model.len() == capacity => model.pop(),
                            None => None,
                        };
                        model.insert(0, (key, step));
                        assert_eq!(cache.insert(key, step), evicted);
                    }
                }
                assert_eq!(cache.len(), model.len());
            }
        }
    }

    #[test]
    fn test_iter() {
        let mut cache = RingBufferCache::new(3);

        cache.insert(1, "one");
        cache.insert(2, "two");
        cache.insert(3, "three");

        let items: Vec<_> = cache.iter().collect();
        assert_eq!(items.len(), 3);
    }

    #[test]
    fn test_capacity_one() {
        let mut cache = RingBufferCache::new(1);

        cache.insert(1, "one");
        assert_eq!(cache.get(&1), Some(&"one"));

        let evicted = cache.insert(2, "two");
        assert_eq!(evicted, Some((1, "one")));
        assert_eq!(cache.get(&2), Some(&"two"));
        assert_eq!(cache.get(&1), None);
    }
}
