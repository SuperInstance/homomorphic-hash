**A teaching toy. It has not been reviewed and must not protect anything.**

# si-homomorphic-hash

Additive and multiset hashing over the Ristretto group (Curve25519), written
to show how the idea works. There are no published test vectors for this
construction, and nothing here should be used where a hash is load-bearing.

## The idea in one paragraph

An ordinary hash of a collection must be recomputed from scratch when one
element changes, because the output is deliberately unrelated to its inputs.
A *homomorphic* hash gives up some of that unrelatedness in exchange for
algebra: the hash of a union is the sum of the hashes, so an element can be
added or removed by adding or subtracting its individual hash. The price is
exactly the structure you gain — anyone can combine hashes of pieces they
have never seen together, and order and grouping are invisible to the result.
That trade is the whole subject of this crate.

## Mathematics

Let `G` be the Ristretto group: a prime-order group (order
`l = 2^252 + 27742317777372353535851937790883648493`) with an efficiently
computable group operation written additively, identity `0`, and inverses
`-P`. Ristretto is a quotient construction over Curve25519 that removes the
cofactor complications of raw Edwards-curve points, so every element behaves
like an element of a prime-order group.

Fix a hash-to-group map `h : {0,1}* -> G`. This crate defines

```text
h(m) = from_uniform_bytes(SHA-512("homomorphic-hash-v2" || m))
```

where `from_uniform_bytes` is curve25519-dalek's map from 64 uniform bytes to
a group element. The constant prefix is a domain separator: it keeps these
hashes distinct from hashes of the same bytes in other protocols.

The hash of a multiset `S = {m_1, ..., m_n}` (duplicates counted) is

```text
H(S) = h(m_1) + h(m_2) + ... + h(m_n)        (group addition)
```

Three consequences follow immediately, and they are the API:

1. **Union.** `H(A union B) = H(A) + H(B)`, because addition is associative
   and commutative. Order does not matter; grouping does not matter.
2. **Difference.** If `B` is a sub-multiset of `A`, then
   `H(A \ B) = H(A) - H(B)`. Removal is subtraction of the element's hash.
3. **Multiplicity.** `k` copies of `m` contribute `k * h(m)` (scalar
   multiplication), so duplicates are counted, unlike a set hash.

The empty multiset hashes to the identity `0`, which is the identity for
union. Note what is *not* claimed: `H` does not add message contents, does
not hide its inputs (anyone can hash a guessed element and compare), and its
collision resistance rests on nobody finding distinct multisets whose
hash-to-group images sum to the same point — a discrete-logarithm-flavoured
assumption this toy does not analyse.

### Worked example

Write `a = h("hello")` and `b = h("world")`. Then

```text
H({hello, world})        = a + b
H({hello, world, hello}) = 2a + b
H({hello, world}) - H({world}) = a = H({hello})
```

Each line is one group operation once `a` and `b` are known; no rehashing of
the collection is needed. That is the incremental-update property in
miniature.

## Install

```toml
[dependencies]
si-homomorphic-hash = "0.2"
```

## Usage

```rust
use si_homomorphic_hash::AdditiveHash;

let h1 = AdditiveHash::hash_single(b"hello");
let h2 = AdditiveHash::hash_single(b"world");
let combined = h1.add(&h2);

// Same as hashing both together: H([a, b]) = H([a]) + H([b]).
let both = AdditiveHash::hash_many(&[b"hello", b"world"]);
assert!(combined.eq(&both));

// Removal is subtraction.
assert!(combined.sub(&h2).eq(&h1));
assert!(AdditiveHash::zero().add(&h1).eq(&h1));
```

Multisets with counts, and sets that refuse duplicates, are separate types
because they make different promises:

```rust
use si_homomorphic_hash::{IncrementalHash, MultiSetHash};

// MultiSetHash counts duplicates and supports merge/subtract.
let mut bag = MultiSetHash::from_elements(&[b"a", b"a", b"b"]);
assert_eq!(bag.count(b"a"), 2);
assert_eq!(bag.total_count(), 3);
assert!(bag.remove(b"a"));
assert_eq!(bag.count(b"a"), 1);

// IncrementalHash is a set: inserting a duplicate is a no-op returning false.
let mut set = IncrementalHash::new();
assert!(set.insert(b"hello"));
assert!(!set.insert(b"hello"));
assert!(set.remove(b"hello"));
assert!(set.is_empty());
```

## API

| Type | Meaning | Key operations |
|---|---|---|
| `AdditiveHash` | One group element, the hash value | `hash_single`, `hash_many`, `add`, `sub`, `scale`, `zero`, `to_bytes` (32-byte compressed form) |
| `MultiSetHash` | Multiset with per-element counts kept alongside the hash | `insert`, `remove`, `count`, `merge`, `subtract`, `total_count`, `distinct_count` |
| `IncrementalHash` | Set (duplicates refused) with the same incremental hash | `insert -> bool`, `remove -> bool`, `contains`, `len` |
| `HashToCurve` | Standalone hash-to-group helpers | `hash_sha256`, `hash_with_context`, `hash_independent`, `hash_batch` |
| `CollisionTester` | Duplicate-output sanity check over generated strings | `test_additive_hash`, `test_sha256`, `uniqueness_count` |

Details worth knowing, all verified against the source:

- `MultiSetHash::subtract` ignores copies you do not hold: counts never go
  below zero, so subtracting a larger multiset saturates instead of wrapping.
  Counts saturate at `u64::MAX` on insert/merge, and the hash is kept in step
  with the *added* count, not the requested one.
- `HashToCurve` is a *different* construction from `AdditiveHash`'s internal
  map (two domain-separated SHA-256 blocks instead of one SHA-512), so
  `HashToCurve::hash_sha256(m)` is not `AdditiveHash::hash_single(m).point`.
  `hash_with_context` length-prefixes the context so bytes cannot be moved
  between context and message without changing the result.
- `CollisionTester` hashes `test-msg-0`, `test-msg-1`, ... (at most
  `MAX_ATTEMPTS = 10_000`) and looks for equal outputs. That catches a broken
  implementation; it does not measure collision resistance against an
  adversary who chooses inputs.

## Complexity

Hashing one element is one SHA-512 plus one hash-to-group map: `O(|m|)`.
`hash_many` over `n` elements is `n` such hashes and `n` group additions.
Incremental insert/remove/merge of one element is `O(1)` group operations
plus a hash-map update; `MultiSetHash` and `IncrementalHash` also store the
elements themselves, so their memory is `O(total bytes stored)`, not `O(1)` —
the hash alone would fit in 32 bytes, the bookkeeping does not.

## Limits and failure modes

- **Teaching toy**: no review, no test vectors, no security claim. Do not
  protect anything with it.
- The hash is public and deterministic: low-entropy elements can be guessed
  and checked. It is not a commitment and hides nothing.
- Anyone holding hashes can add, subtract, and scale them. If your protocol
  needs "only the owner can update", this algebra is the opposite of that.
- Equality of hashes is equality of group elements; two different multisets
  with equal hashes are a collision, and this crate offers no bound on how
  hard those are to find.

## Examples and measured numbers

```bash
cargo run --example basic
cargo run --release --example proving_ground
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

`examples/basic.rs` hashes two messages separately and together and checks
the homomorphic property; `examples/proving_ground.rs` is the scale harness.
Measured scale numbers: [docs/THOR-PROVING-GROUND.md](docs/THOR-PROVING-GROUND.md).

## References

- Clarke, D. et al. "Incremental Multiset Hash Functions and Their
  Application to Memory Integrity Checking." ASIACRYPT 2003. (The MSet-Hash
  idea this crate imitates.)
- Hamburg, M. "Decaf: Eliminating Cofactors Through Point Compression."
  CRYPTO 2015; and the Ristretto specification, ristretto.group.
- RFC 9496, "The ristretto255 and decaf448 Groups."

## Related crates

- [si-commitment-scheme](https://crates.io/crates/si-commitment-scheme) — A teaching toy that must not protect anything: Pedersen and salted hash commitments
- [si-zero-knowledge](https://crates.io/crates/si-zero-knowledge) — Teaching toy, must not protect anything: Schnorr and DLEQ proofs, sigma transcripts, Fiat-Shamir

## License

MIT
