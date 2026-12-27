// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use si_homomorphic_hash::AdditiveHash;
    let a = AdditiveHash::hash_single(b"hello");
    let b = AdditiveHash::hash_single(b"world");
    assert_eq!(a.add(&b), AdditiveHash::hash_many(&[b"hello", b"world"]));
}
