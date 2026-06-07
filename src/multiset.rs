//! Multi-set hash (MSet-Hash) from elliptic curve operations.
//!
//! A hash of a multiset that supports union and difference operations.
//! H(A ∪ B) = H(A) + H(B), H(A - B) = H(A) - H(B).

use crate::additive::AdditiveHash;
use std::collections::HashMap;

/// A multi-set hash.
#[derive(Debug, Clone)]
pub struct MultiSetHash {
    /// The accumulated hash value.
    hash: AdditiveHash,
    /// Element counts (for multiset semantics).
    counts: HashMap<Vec<u8>, u64>,
}

impl MultiSetHash {
    /// Create an empty multi-set hash.
    pub fn new() -> Self {
        Self {
            hash: AdditiveHash::zero(),
            counts: HashMap::new(),
        }
    }

    /// Create from a slice of elements (may contain duplicates).
    pub fn from_elements(elements: &[&[u8]]) -> Self {
        let mut msh = Self::new();
        for elem in elements {
            msh.insert(elem);
        }
        msh
    }

    /// Add an element to the multiset.
    pub fn insert(&mut self, element: &[u8]) {
        let count = self.counts.entry(element.to_vec()).or_insert(0);
        *count += 1;
        let elem_hash = AdditiveHash::hash_single(element);
        self.hash = self.hash.add(&elem_hash);
    }

    /// Remove one occurrence of an element.
    pub fn remove(&mut self, element: &[u8]) -> bool {
        if let Some(count) = self.counts.get_mut(element) {
            if *count > 0 {
                *count -= 1;
                let elem_hash = AdditiveHash::hash_single(element);
                self.hash = self.hash.sub(&elem_hash);
                if *count == 0 {
                    self.counts.remove(element);
                }
                return true;
            }
        }
        false
    }

    /// Get the count of an element.
    pub fn count(&self, element: &[u8]) -> u64 {
        self.counts.get(element).copied().unwrap_or(0)
    }

    /// Merge another multiset hash into this one (union).
    pub fn merge(&mut self, other: &MultiSetHash) {
        self.hash = self.hash.add(&other.hash);
        for (elem, count) in &other.counts {
            *self.counts.entry(elem.clone()).or_insert(0) += count;
        }
    }

    /// Subtract another multiset hash from this one (difference).
    pub fn subtract(&mut self, other: &MultiSetHash) {
        self.hash = self.hash.sub(&other.hash);
        for (elem, count) in &other.counts {
            let entry = self.counts.entry(elem.clone()).or_insert(0);
            *entry = entry.saturating_sub(*count);
            if *entry == 0 {
                self.counts.remove(elem);
            }
        }
    }

    /// Get the current hash value.
    pub fn hash(&self) -> &AdditiveHash {
        &self.hash
    }

    /// Total number of elements (counting duplicates).
    pub fn total_count(&self) -> u64 {
        self.counts.values().sum()
    }

    /// Number of distinct elements.
    pub fn distinct_count(&self) -> usize {
        self.counts.len()
    }

    /// Whether the multiset is empty.
    pub fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }
}

impl Default for MultiSetHash {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_and_count() {
        let mut msh = MultiSetHash::new();
        msh.insert(b"a");
        msh.insert(b"a");
        msh.insert(b"b");
        assert_eq!(msh.count(b"a"), 2);
        assert_eq!(msh.count(b"b"), 1);
        assert_eq!(msh.total_count(), 3);
    }

    #[test]
    fn remove_decrements_count() {
        let mut msh = MultiSetHash::new();
        msh.insert(b"a");
        msh.insert(b"a");
        msh.remove(b"a");
        assert_eq!(msh.count(b"a"), 1);
    }

    #[test]
    fn merge_preserves_hash() {
        let mut msh1 = MultiSetHash::from_elements(&[b"a", b"b"]);
        let msh2 = MultiSetHash::from_elements(&[b"c", b"d"]);
        msh1.merge(&msh2);
        let combined = MultiSetHash::from_elements(&[b"a", b"b", b"c", b"d"]);
        assert!(msh1.hash() == combined.hash());
    }

    #[test]
    fn subtract_restores() {
        let mut msh = MultiSetHash::from_elements(&[b"a", b"b", b"c"]);
        let sub = MultiSetHash::from_elements(&[b"b"]);
        msh.subtract(&sub);
        assert_eq!(msh.count(b"a"), 1);
        assert_eq!(msh.count(b"b"), 0);
        assert_eq!(msh.count(b"c"), 1);
    }

    #[test]
    fn empty_multiset() {
        let msh = MultiSetHash::new();
        assert!(msh.is_empty());
        assert_eq!(msh.total_count(), 0);
    }
}
