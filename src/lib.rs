#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

pub mod additive;
pub mod collision;
pub mod curve;
pub mod incremental;
pub mod multiset;

pub use additive::AdditiveHash;
pub use collision::CollisionTester;
pub use curve::HashToCurve;
pub use incremental::IncrementalHash;
pub use multiset::MultiSetHash;
