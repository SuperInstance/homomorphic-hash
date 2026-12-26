//! Duplicate check over generated strings.
//!
//! It hashes a run of different fixed strings and looks for equal outputs.
//! This catches a broken implementation. It says nothing about whether
//! anyone can find collisions on purpose.

use crate::additive::AdditiveHash;
use sha2::{Digest, Sha256};

/// Duplicate-output checker.
#[derive(Debug, Clone)]
pub struct CollisionTester {
    /// Number of attempts to try.
    pub attempts: usize,
}

impl CollisionTester {
    /// Largest number of messages one call will hash.
    pub const MAX_ATTEMPTS: usize = 10_000;

    fn tries(&self) -> usize {
        self.attempts.min(Self::MAX_ATTEMPTS)
    }

    /// Create a new tester with the given number of attempts.
    pub fn new(attempts: usize) -> Self {
        Self { attempts }
    }

    /// Returns `true` if the generated strings all got different hashes.
    /// At most [`Self::MAX_ATTEMPTS`] strings are tried.
    pub fn test_additive_hash(&self) -> bool {
        let mut seen = std::collections::HashSet::new();
        for i in 0..self.tries() {
            let msg = format!("test-msg-{}", i);
            let hash = AdditiveHash::hash_single(msg.as_bytes());
            let bytes = hash.to_bytes();
            if seen.contains(&bytes) {
                return false; // Found a collision!
            }
            seen.insert(bytes);
        }
        true
    }

    /// The same check with plain SHA-256, for comparison.
    pub fn test_sha256(&self) -> bool {
        let mut seen = std::collections::HashSet::new();
        for i in 0..self.tries() {
            let msg = format!("test-msg-{}", i);
            let mut hasher = Sha256::new();
            hasher.update(msg.as_bytes());
            let hash = hasher.finalize();
            let bytes: [u8; 32] = hash.into();
            if seen.contains(&bytes) {
                return false;
            }
            seen.insert(bytes);
        }
        true
    }

    /// Number of strings hashed before two outputs were equal, or the number
    /// tried (at most [`Self::MAX_ATTEMPTS`]) if none were.
    pub fn uniqueness_count(&self) -> usize {
        let mut seen = std::collections::HashSet::new();
        for i in 0..self.tries() {
            let msg = format!("unique-test-{}", i);
            let hash = AdditiveHash::hash_single(msg.as_bytes());
            let bytes = hash.to_bytes();
            if seen.contains(&bytes) {
                return i;
            }
            seen.insert(bytes);
        }
        self.tries()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn additive_no_collisions() {
        let tester = CollisionTester::new(1000);
        assert!(tester.test_additive_hash());
    }

    #[test]
    fn sha256_no_collisions() {
        let tester = CollisionTester::new(1000);
        assert!(tester.test_sha256());
    }

    #[test]
    fn uniqueness_count_high() {
        let tester = CollisionTester::new(500);
        let count = tester.uniqueness_count();
        assert_eq!(count, 500);
    }

    #[test]
    fn different_messages_different_hashes() {
        let h1 = AdditiveHash::hash_single(b"message-1");
        let h2 = AdditiveHash::hash_single(b"message-2");
        assert_ne!(h1.to_bytes(), h2.to_bytes());
    }
}
