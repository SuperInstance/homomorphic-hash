//! Basic use: hash separately, add, compare with hashing together.
//! Teaching toy only -- must not protect anything.
use si_homomorphic_hash::{AdditiveHash, MultiSetHash};

fn main() {
    let h1 = AdditiveHash::hash_single(b"hello");
    let h2 = AdditiveHash::hash_single(b"world");
    let combined = h1.add(&h2);
    let both = AdditiveHash::hash_many(&[b"hello", b"world"]);
    assert_eq!(combined, both);
    assert_eq!(combined.sub(&h2), h1);
    println!("combined hash: {}", hex(&combined.to_bytes()));

    let mut set = MultiSetHash::from_elements(&[b"apple", b"apple", b"pear"]);
    assert_eq!(set.count(b"apple"), 2);
    assert!(set.remove(b"apple"));
    assert_eq!(set.total_count(), 2);
    println!(
        "multiset ok: {} elements, {} distinct",
        set.total_count(),
        set.distinct_count()
    );
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
