**A teaching toy. It has not been reviewed and must not protect anything.**

# si-homomorphic-hash

Additive hashing over the Ristretto group (Curve25519), written to show how the idea works. There are no published test vectors for this construction.

## Features

- **Additive hashing** — the hash of several messages is the sum of their hashes: H([a, b]) = H([a]) + H([b])
- **Hash-to-group** — deterministic mapping of bytes to group elements
- **Incremental hashing** — add/remove elements without recomputing
- **Multi-set hash** — union and difference of hashed multisets; difference ignores copies you do not hold
- **Duplicate check** — hashes generated strings and looks for equal outputs; this does not measure collision resistance

## Install

```bash
cargo add si-homomorphic-hash
```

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

MIT
