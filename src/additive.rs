//! Additively homomorphic hash over elliptic curve groups.
//!
//! Hash function H where H(a + b) = H(a) + H(b) in the group.
//! Uses Curve25519 Ristretto for the group structure.

use curve25519_dalek::constants::RISTRETTO_BASEPOINT_POINT;
use curve25519_dalek::ristretto::RistrettoPoint;
use curve25519_dalek::scalar::Scalar;
use sha2::{Digest, Sha256};

/// An additively homomorphic hash function.
#[derive(Debug, Clone, PartialEq)]
pub struct AdditiveHash {
    /// The hash value as a Ristretto point.
    pub point: RistrettoPoint,
}

impl AdditiveHash {
    /// Hash a single message to a curve point.
    pub fn hash_single(message: &[u8]) -> Self {
        let point = Self::hash_to_point(message);
        Self { point }
    }

    /// Hash multiple messages and sum the results (homomorphic property).
    pub fn hash_many(messages: &[&[u8]]) -> Self {
        let mut sum = RistrettoPoint::default();
        for msg in messages {
            sum += Self::hash_to_point(msg);
        }
        Self { point: sum }
    }

    /// Add two hashes (homomorphic addition).
    pub fn add(&self, other: &AdditiveHash) -> AdditiveHash {
        AdditiveHash {
            point: self.point + other.point,
        }
    }

    /// Subtract two hashes.
    pub fn sub(&self, other: &AdditiveHash) -> AdditiveHash {
        AdditiveHash {
            point: self.point - other.point,
        }
    }

    /// Scale the hash by a scalar.
    pub fn scale(&self, scalar: &Scalar) -> AdditiveHash {
        AdditiveHash {
            point: scalar * self.point,
        }
    }

    /// Get the compressed bytes of this hash.
    pub fn to_bytes(&self) -> [u8; 32] {
        self.point.compress().to_bytes()
    }

    /// Hash a message to a curve point using a deterministic encoding.
    fn hash_to_point(message: &[u8]) -> RistrettoPoint {
        let mut hasher = Sha256::new();
        hasher.update(b"homomorphic-hash-v1");
        hasher.update(message);
        let hash = hasher.finalize();
        let scalar = Scalar::from_bytes_mod_order(hash.into());
        scalar * RISTRETTO_BASEPOINT_POINT
    }

    /// The zero/identity hash.
    pub fn zero() -> Self {
        Self {
            point: RistrettoPoint::default(),
        }
    }
}

impl Default for AdditiveHash {
    fn default() -> Self {
        Self::zero()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_hash_deterministic() {
        let h1 = AdditiveHash::hash_single(b"hello");
        let h2 = AdditiveHash::hash_single(b"hello");
        assert!(h1 == h2);
    }

    #[test]
    fn different_inputs_different_hashes() {
        let h1 = AdditiveHash::hash_single(b"hello");
        let h2 = AdditiveHash::hash_single(b"world");
        assert!(h1 != h2);
    }

    #[test]
    fn homomorphic_addition() {
        // H(a) + H(b) == H(a, b) (hash of both summed)
        let ha = AdditiveHash::hash_single(b"hello");
        let hb = AdditiveHash::hash_single(b"world");
        let hab = AdditiveHash::hash_many(&[b"hello", b"world"]);
        assert!(ha.add(&hb) == hab);
    }

    #[test]
    fn homomorphic_subtraction_inverse() {
        let ha = AdditiveHash::hash_single(b"hello");
        let hb = AdditiveHash::hash_single(b"world");
        let sum = ha.add(&hb);
        let recovered = sum.sub(&hb);
        assert!(recovered == ha);
    }

    #[test]
    fn zero_hash_identity() {
        let z = AdditiveHash::zero();
        let h = AdditiveHash::hash_single(b"test");
        assert!(z.add(&h) == h);
    }

    #[test]
    fn scaling_works() {
        let h = AdditiveHash::hash_single(b"test");
        let scaled = h.scale(&Scalar::from(2u64));
        let doubled = h.add(&h);
        assert!(scaled == doubled);
    }
}
