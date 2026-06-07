//! Hash-to-curve encoding functions.
//!
//! Deterministic methods for encoding arbitrary data as elliptic curve points
//! on Curve25519 (Ristretto), suitable for use in homomorphic hashing.

use curve25519_dalek::constants::RISTRETTO_BASEPOINT_POINT;
use curve25519_dalek::ristretto::RistrettoPoint;
use curve25519_dalek::scalar::Scalar;
use sha2::{Sha256, Digest};

/// Hash-to-curve utility.
pub struct HashToCurve;

impl HashToCurve {
    /// Hash a message to a Ristretto point using SHA-256 and scalar multiplication.
    ///
    /// This is a simplified hash-to-curve: hash the message to a scalar,
    /// then multiply by the basepoint.
    pub fn hash_sha256(message: &[u8]) -> RistrettoPoint {
        let mut hasher = Sha256::new();
        hasher.update(b"hash-to-curve-sha256");
        hasher.update(message);
        let hash = hasher.finalize();
        let scalar = Scalar::from_bytes_mod_order(hash.into());
        scalar * RISTRETTO_BASEPOINT_POINT
    }

    /// Hash with a domain separator / context string.
    pub fn hash_with_context(message: &[u8], context: &[u8]) -> RistrettoPoint {
        let mut hasher = Sha256::new();
        hasher.update(b"hash-to-curve-v1");
        hasher.update(context);
        hasher.update(message);
        let hash = hasher.finalize();
        let scalar = Scalar::from_bytes_mod_order(hash.into());
        scalar * RISTRETTO_BASEPOINT_POINT
    }

    /// Hash to a point different from the basepoint by using two hash invocations.
    pub fn hash_independent(message: &[u8]) -> (RistrettoPoint, RistrettoPoint) {
        let p1 = Self::hash_with_context(message, b"point-1");
        let p2 = Self::hash_with_context(message, b"point-2");
        (p1, p2)
    }

    /// Hash multiple messages to points and return them.
    pub fn hash_batch(messages: &[&[u8]]) -> Vec<RistrettoPoint> {
        messages.iter().map(|m| Self::hash_sha256(m)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_deterministic() {
        let p1 = HashToCurve::hash_sha256(b"test");
        let p2 = HashToCurve::hash_sha256(b"test");
        assert_eq!(p1, p2);
    }

    #[test]
    fn different_messages_different_points() {
        let p1 = HashToCurve::hash_sha256(b"hello");
        let p2 = HashToCurve::hash_sha256(b"world");
        assert_ne!(p1, p2);
    }

    #[test]
    fn context_separates() {
        let p1 = HashToCurve::hash_with_context(b"test", b"ctx-a");
        let p2 = HashToCurve::hash_with_context(b"test", b"ctx-b");
        assert_ne!(p1, p2);
    }

    #[test]
    fn batch_hashing() {
        let msgs: Vec<&[u8]> = vec![b"a", b"b", b"c"];
        let points = HashToCurve::hash_batch(&msgs);
        assert_eq!(points.len(), 3);
        assert_ne!(points[0], points[1]);
    }

    #[test]
    fn independent_points() {
        let (p1, p2) = HashToCurve::hash_independent(b"test");
        assert_ne!(p1, p2);
    }
}
