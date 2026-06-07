//! # si-homomorphic-hash
//!
//! Additively homomorphic hash functions, hash-to-curve, incremental hashing,
//! multi-set hash (MSet-Hash), and collision resistance testing.
//!
//! ## Modules
//!
//! - [`additive`] — Additively homomorphic hash over elliptic curve groups
//! - [`curve`] — Hash-to-curve encoding functions
//! - [`incremental`] — Incremental hash updates (add/remove elements)
//! - [`multiset`] — Multi-set hash (MSet-Hash) from EC
//! - [`collision`] — Collision resistance testing utilities

pub mod additive;
pub mod curve;
pub mod incremental;
pub mod multiset;
pub mod collision;

pub use additive::AdditiveHash;
pub use curve::HashToCurve;
pub use incremental::IncrementalHash;
pub use multiset::MultiSetHash;
pub use collision::CollisionTester;
