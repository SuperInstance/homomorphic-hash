//! Incremental hash updates (add/remove elements).
//!
//! An incremental hash that supports adding and removing elements
//! without recomputing from scratch, using homomorphic properties.

use crate::additive::AdditiveHash;
use std::collections::HashSet;

/// An incremental hash that supports adding and removing elements.
#[derive(Debug, Clone)]
pub struct IncrementalHash {
    /// Current hash value.
    hash: AdditiveHash,
    /// Set of elements currently included (for duplicate prevention).
    elements: HashSet<Vec<u8>>,
}

impl IncrementalHash {
    /// Create a new empty incremental hash.
    pub fn new() -> Self {
        Self {
            hash: AdditiveHash::zero(),
            elements: HashSet::new(),
        }
    }

    /// Create an incremental hash pre-loaded with elements.
    pub fn from_elements(elements: &[&[u8]]) -> Self {
        let mut ih = Self::new();
        for elem in elements {
            ih.insert(elem);
        }
        ih
    }

    /// Add an element to the hash.
    pub fn insert(&mut self, element: &[u8]) -> bool {
        if self.elements.contains(element) {
            return false;
        }
        let elem_hash = AdditiveHash::hash_single(element);
        self.hash = self.hash.add(&elem_hash);
        self.elements.insert(element.to_vec());
        true
    }

    /// Remove an element from the hash.
    pub fn remove(&mut self, element: &[u8]) -> bool {
        if !self.elements.contains(element) {
            return false;
        }
        let elem_hash = AdditiveHash::hash_single(element);
        self.hash = self.hash.sub(&elem_hash);
        self.elements.remove(element);
        true
    }

    /// Get the current hash value.
    pub fn hash(&self) -> &AdditiveHash {
        &self.hash
    }

    /// Number of elements in the set.
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Whether the set is empty.
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// Check if an element is in the set.
    pub fn contains(&self, element: &[u8]) -> bool {
        self.elements.contains(element)
    }
}

impl Default for IncrementalHash {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_hash() {
        let mut ih = IncrementalHash::new();
        ih.insert(b"hello");
        assert_eq!(ih.len(), 1);
        assert!(!ih.is_empty());
    }

    #[test]
    fn insert_remove_restores() {
        let mut ih = IncrementalHash::new();
        ih.insert(b"hello");
        let _hash_before = ih.hash().to_bytes();
        ih.remove(b"hello");
        let hash_after = ih.hash().to_bytes();
        // After removing all elements, hash should be the zero hash
        let zero = AdditiveHash::zero();
        assert_eq!(hash_after, zero.to_bytes());
    }

    #[test]
    fn duplicate_insert_fails() {
        let mut ih = IncrementalHash::new();
        assert!(ih.insert(b"hello"));
        assert!(!ih.insert(b"hello")); // duplicate
        assert_eq!(ih.len(), 1);
    }

    #[test]
    fn remove_nonexistent_fails() {
        let mut ih = IncrementalHash::new();
        assert!(!ih.remove(b"nope"));
    }

    #[test]
    fn from_elements() {
        let ih = IncrementalHash::from_elements(&[b"a", b"b", b"c"]);
        assert_eq!(ih.len(), 3);
        assert!(ih.contains(b"a"));
        assert!(ih.contains(b"b"));
        assert!(ih.contains(b"c"));
    }

    #[test]
    fn order_independent() {
        let mut ih1 = IncrementalHash::new();
        ih1.insert(b"a");
        ih1.insert(b"b");
        ih1.insert(b"c");

        let mut ih2 = IncrementalHash::new();
        ih2.insert(b"c");
        ih2.insert(b"a");
        ih2.insert(b"b");

        assert!(ih1.hash() == ih2.hash());
    }
}
