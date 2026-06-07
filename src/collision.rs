//! Collision resistance testing utilities.
//!
//! Test the collision resistance of hash functions by searching for
//! inputs that produce the same hash output.

use crate::additive::AdditiveHash;
use sha2::{Sha256, Digest};

/// Collision resistance tester.
#[derive(Debug, Clone)]
pub struct CollisionTester {
    /// Number of attempts to try.
    pub attempts: usize,
}

impl CollisionTester {
    /// Create a new tester with the given number of attempts.
    pub fn new(attempts: usize) -> Self {
        Self { attempts }
    }

    /// Test collision resistance of the additive hash.
    ///
    /// Returns `true` if no collisions were found (expected for secure hashes).
    pub fn test_additive_hash(&self) -> bool {
        let mut seen = std::collections::HashSet::new();
        for i in 0..self.attempts {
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

    /// Test collision resistance of SHA-256 for comparison.
    pub fn test_sha256(&self) -> bool {
        let mut seen = std::collections::HashSet::new();
        for i in 0..self.attempts {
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

    /// Count how many hashes can be generated before seeing a duplicate byte.
    /// Useful for verifying hash quality.
    pub fn uniqueness_count(&self) -> usize {
        let mut seen = std::collections::HashSet::new();
        for i in 0..self.attempts {
            let msg = format!("unique-test-{}", i);
            let hash = AdditiveHash::hash_single(msg.as_bytes());
            let bytes = hash.to_bytes();
            if seen.contains(&bytes) {
                return i;
            }
            seen.insert(bytes);
        }
        self.attempts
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
