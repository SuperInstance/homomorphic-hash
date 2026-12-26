//! Hash-to-curve encoding functions.
//!
//! Deterministic methods for encoding arbitrary data as elliptic curve points
//! on Curve25519 (Ristretto), suitable for use in homomorphic hashing.

use curve25519_dalek::ristretto::RistrettoPoint;
use sha2::{Digest, Sha256};

/// Hash-to-curve utility.
pub struct HashToCurve;

impl HashToCurve {
    /// Hash a message to a Ristretto point: two SHA-256 blocks fed to the
    /// library's hash-to-group.
    pub fn hash_sha256(message: &[u8]) -> RistrettoPoint {
        Self::to_group(&[b"hash-to-curve-sha256-v2", message])
    }

    /// Hash with a domain separator / context string.
    pub fn hash_with_context(message: &[u8], context: &[u8]) -> RistrettoPoint {
        // The length keeps the end of the context apart from the message.
        let length = (context.len() as u64).to_le_bytes();
        Self::to_group(&[b"hash-to-curve-v2", &length, context, message])
    }

    fn to_group(parts: &[&[u8]]) -> RistrettoPoint {
        let mut wide = [0u8; 64];
        for (block, half) in wide.chunks_mut(32).enumerate() {
            let mut hasher = Sha256::new();
            hasher.update([block as u8]);
            for part in parts {
                hasher.update(part);
            }
            half.copy_from_slice(&hasher.finalize());
        }
        RistrettoPoint::from_uniform_bytes(&wide)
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
