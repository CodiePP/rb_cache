use std::collections::HashMap;
use std::hash::Hash;

/// A fixed-size ring buffer cache with LRU eviction policy.
/// 
/// When the cache is full and a new item is inserted, the oldest item
/// (least recently inserted) is evicted.
pub struct RingBufferCache<K, V> {
    /// Maximum capacity of the cache
    capacity: usize,
    /// HashMap for O(1) lookups
    map: HashMap<K, V>,
    /// Ring buffer to track insertion order
    ring: Vec<Option<K>>,
    /// Current position in the ring buffer
    head: usize,
    /// Number of elements currently in the cache
    size: usize,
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
            ring: vec![None; capacity],
            head: 0,
            size: 0,
        }
    }

    /// Inserts a key-value pair into the cache.
    /// 
    /// If the cache is at capacity, evicts the oldest entry.
    /// If the key already exists, updates its value.
    /// 
    /// Returns the evicted key-value pair if eviction occurred.
    pub fn insert(&mut self, key: K, value: V) -> Option<(K, V)> {
        // Check if key already exists
        if self.map.contains_key(&key) {
            self.map.insert(key, value);
            return None;
        }

        let mut evicted = None;

        // If at capacity, evict the oldest entry
        if self.size == self.capacity {
            if let Some(old_key) = self.ring[self.head].take() {
                if let Some(old_value) = self.map.remove(&old_key) {
                    evicted = Some((old_key, old_value));
                }
            }
        } else {
            self.size += 1;
        }

        // Insert new entry
        self.ring[self.head] = Some(key.clone());
        self.map.insert(key, value);

        // Move head forward
        self.head = (self.head + 1) % self.capacity;

        evicted
    }

    /// Gets a reference to the value associated with the key.
    pub fn get(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    /// Gets a mutable reference to the value associated with the key.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.map.get_mut(key)
    }

    /// Checks if the cache contains the specified key.
    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    /// Returns the number of elements in the cache.
    pub fn len(&self) -> usize {
        self.size
    }

    /// Returns true if the cache is empty.
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// Returns the maximum capacity of the cache.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Clears all entries from the cache.
    pub fn clear(&mut self) {
        self.map.clear();
        self.ring.fill(None);
        self.head = 0;
        self.size = 0;
    }

    /// Returns an iterator over the cache entries.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.map.iter()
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
        
        assert_eq!(cache.get(&String::from("hello")), Some(&String::from("world")));
        
        cache.insert(String::from("baz"), String::from("qux"));
        
        assert_eq!(cache.get(&String::from("hello")), None);
        assert_eq!(cache.get(&String::from("baz")), Some(&String::from("qux")));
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
