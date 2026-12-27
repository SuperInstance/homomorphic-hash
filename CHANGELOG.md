# Changelog

## 0.2.2

Textbook documentation release: README rewritten to textbook standard (mathematics, worked examples, API, complexity, limits) verified against the source; no API changes; fixed pre-existing broken rustdoc intra-doc links so  is warning-free.

## 0.2.1

Hardening release: homepage=repository removed (STANDARDS); version 0.2.0->0.2.1; README related-crates cross-links; CI: fmt + clippy --all-targets + timeout/concurrency caps.

## 0.2.0

- Messages are now mapped with the library's hash-to-group. **All hash values change**; recompute stored ones.
- `MultiSetHash::subtract` of copies that are not held no longer leaves the hash out of step with the contents.
- Very large counts stop at `u64::MAX` instead of overflowing.
- `hash_with_context` keeps context and message apart.
- `CollisionTester` hashes at most 10,000 strings, and its docs say what it can show.
- Unused dependencies removed. Licence field is MIT, matching the LICENSE file.
- Marked as a teaching toy.
