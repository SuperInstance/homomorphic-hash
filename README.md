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

// Same as hashing both together
let both = AdditiveHash::hash_many(&[b"hello", b"world"]);
assert!(combined.eq(&both));
```

## Example

`examples/basic.rs` hashes two messages separately and together and checks the homomorphic property; `examples/proving_ground.rs` is the scale harness.

```bash
cargo run --example basic
cargo run --release --example proving_ground
```

Measured scale numbers: [docs/THOR-PROVING-GROUND.md](docs/THOR-PROVING-GROUND.md).

## Related crates

- [si-commitment-scheme](https://crates.io/crates/si-commitment-scheme) — A teaching toy that must not protect anything: Pedersen and salted hash commitments
- [si-zero-knowledge](https://crates.io/crates/si-zero-knowledge) — Teaching toy, must not protect anything: Schnorr and DLEQ proofs, sigma transcripts, Fiat-Shamir

## License

MIT
