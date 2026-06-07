# si-homomorphic-hash

Additively homomorphic hash functions, hash-to-curve, incremental hashing,
multi-set hash (MSet-Hash), and collision resistance testing in Rust.

## Features

- **Additive hashing** — homomorphic H(a) + H(b) = H(a + b) over Curve25519
- **Hash-to-curve** — deterministic encoding of data as curve points
- **Incremental hashing** — add/remove elements without recomputing
- **Multi-set hash** — union and difference operations on hashed multisets
- **Collision testing** — verify collision resistance of hash functions

## Usage

```rust
use si_homomorphic_hash::AdditiveHash;

let h1 = AdditiveHash::hash_single(b"hello");
let h2 = AdditiveHash::hash_single(b"world");
let combined = h1.add(&h2);

// Same as hashing both together
let both = AdditiveHash::hash_many(&[b"hello", b"world"]);
assert!(combined.eq(&both));
```

## License

MIT OR Apache-2.0
