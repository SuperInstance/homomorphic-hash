//! Scale harness: deterministic inputs, measured timings.
//! Teaching toy only -- must not protect anything.
use si_homomorphic_hash::{AdditiveHash, MultiSetHash};
use std::time::Instant;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(20_000);
    let items: Vec<Vec<u8>> = (0..n).map(|i| format!("item-{i}").into_bytes()).collect();
    let refs: Vec<&[u8]> = items.iter().map(|v| v.as_slice()).collect();

    let t = Instant::now();
    let whole = AdditiveHash::hash_many(&refs);
    let hash_many_s = t.elapsed().as_secs_f64();

    let half = n / 2;
    let t = Instant::now();
    let left = AdditiveHash::hash_many(&refs[..half]);
    let right = AdditiveHash::hash_many(&refs[half..]);
    let split_s = t.elapsed().as_secs_f64();
    assert_eq!(left.add(&right), whole);

    let t = Instant::now();
    let mut a = MultiSetHash::from_elements(&refs[..half]);
    let b = MultiSetHash::from_elements(&refs[half..]);
    a.merge(&b);
    let merge_s = t.elapsed().as_secs_f64();
    assert_eq!(a.total_count(), n as u64);
    assert_eq!(a.hash(), &whole);

    let t = Instant::now();
    a.subtract(&b);
    let subtract_s = t.elapsed().as_secs_f64();
    assert_eq!(a.total_count(), half as u64);
    assert_eq!(a.hash(), &left);

    println!("n={n} half={half}");
    println!(
        "hash_many_s={hash_many_s:.4} per_item_us={:.2}",
        hash_many_s * 1e6 / n as f64
    );
    println!("split_hash_s={split_s:.4}");
    println!("multiset_build_merge_s={merge_s:.4}");
    println!("multiset_subtract_s={subtract_s:.4}");
    println!("whole_hash_hex={}", hex(&whole.to_bytes()));
    println!("checks=split_add_eq_whole,merge_eq_whole,subtract_eq_left ALL PASS");
}
