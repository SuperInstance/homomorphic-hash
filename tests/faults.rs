use curve25519_dalek::ristretto::RistrettoPoint;
use sha2::{Digest, Sha512};
use si_homomorphic_hash::*;
use std::collections::HashMap;

#[test]
fn elements_are_mapped_with_the_library_hash_to_group() {
    let mut h = Sha512::new();
    h.update(b"homomorphic-hash-v2");
    h.update(b"abc");
    let expected = RistrettoPoint::from_uniform_bytes(&h.finalize().into());
    assert_eq!(AdditiveHash::hash_single(b"abc").point, expected);
}

#[test]
fn context_and_message_do_not_run_together() {
    assert_ne!(
        HashToCurve::hash_with_context(b"c", b"ab"),
        HashToCurve::hash_with_context(b"bc", b"a")
    );
}

#[test]
fn taking_more_copies_than_held_leaves_the_empty_hash() {
    let mut held = MultiSetHash::from_elements(&[b"a"]);
    held.subtract(&MultiSetHash::from_elements(&[b"a", b"a", b"z"]));
    assert!(held.is_empty());
    assert_eq!(held.hash(), &AdditiveHash::zero());
}

#[test]
fn repeated_merging_does_not_overflow() {
    let mut set = MultiSetHash::from_elements(&[b"a", b"b"]);
    for _ in 0..70 {
        let copy = set.clone();
        set.merge(&copy);
    }
    assert_eq!(set.count(b"a"), u64::MAX);
    assert_eq!(set.total_count(), u64::MAX);
}

#[test]
fn the_hash_always_matches_the_counts_under_random_operations() {
    let mut seed = 3u64;
    let mut next = move |m: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 33) % m) as usize
    };
    let names: [&[u8]; 4] = [b"a", b"b", b"c", b"d"];
    for _ in 0..30 {
        let mut set = MultiSetHash::new();
        let mut model: HashMap<&[u8], u64> = HashMap::new();
        for _ in 0..20 {
            let name = names[next(4)];
            let other: Vec<&[u8]> = (0..next(4)).map(|_| names[next(4)]).collect();
            match next(4) {
                0 => {
                    set.insert(name);
                    *model.entry(name).or_default() += 1;
                }
                1 => {
                    set.remove(name);
                    model.entry(name).and_modify(|c| *c = c.saturating_sub(1));
                }
                2 => {
                    set.merge(&MultiSetHash::from_elements(&other));
                    for o in other {
                        *model.entry(o).or_default() += 1;
                    }
                }
                _ => {
                    set.subtract(&MultiSetHash::from_elements(&other));
                    for o in other {
                        model.entry(o).and_modify(|c| *c = c.saturating_sub(1));
                    }
                }
            }
            // Slow way: hash every held copy from nothing.
            let copies: Vec<&[u8]> = model
                .iter()
                .flat_map(|(k, &n)| std::iter::repeat_n(*k, n as usize))
                .collect();
            assert_eq!(set.total_count(), copies.len() as u64);
            assert_eq!(set.hash(), &AdditiveHash::hash_many(&copies));
        }
    }
}

#[test]
fn the_tester_bounds_its_own_work() {
    assert_eq!(CollisionTester::new(10_001).uniqueness_count(), 10_000);
}
