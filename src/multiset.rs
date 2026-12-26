//! Multi-set hash (MSet-Hash) from elliptic curve operations.
//!
//! A hash of a multiset that supports union and difference operations.
//! H(A + B) = H(A) + H(B), and H(A - B) = H(A) - H(B) when B is part of A.

use crate::additive::AdditiveHash;
use curve25519_dalek::scalar::Scalar;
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

    /// Add an element to the multiset. A count already at `u64::MAX` stays there.
    pub fn insert(&mut self, element: &[u8]) {
        self.add_copies(element, 1);
    }

    /// Add up to `copies` of an element, keeping the hash in step with the count.
    fn add_copies(&mut self, element: &[u8], copies: u64) {
        let count = self.counts.entry(element.to_vec()).or_insert(0);
        let added = copies.min(u64::MAX - *count);
        *count += added;
        let points = AdditiveHash::hash_single(element).scale(&Scalar::from(added));
        self.hash = self.hash.add(&points);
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

    /// Merge another multiset hash into this one (union, counts add).
    /// Counts stop at `u64::MAX`.
    pub fn merge(&mut self, other: &MultiSetHash) {
        for (elem, count) in &other.counts {
            self.add_copies(elem, *count);
        }
    }

    /// Subtract another multiset hash from this one (difference). Copies that
    /// are not held here are ignored, so a count never goes below zero.
    pub fn subtract(&mut self, other: &MultiSetHash) {
        for (elem, count) in &other.counts {
            let held = self.count(elem);
            let taken = held.min(*count);
            if taken == 0 {
                continue;
            }
            let points = AdditiveHash::hash_single(elem).scale(&Scalar::from(taken));
            self.hash = self.hash.sub(&points);
            if taken == held {
                self.counts.remove(elem);
            } else {
                self.counts.insert(elem.clone(), held - taken);
            }
        }
    }

    /// Get the current hash value.
    pub fn hash(&self) -> &AdditiveHash {
        &self.hash
    }

    /// Total number of elements (counting duplicates).
    pub fn total_count(&self) -> u64 {
        self.counts.values().fold(0, |a, &b| a.saturating_add(b))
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
