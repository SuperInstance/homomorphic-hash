# Thor proving ground — si-homomorphic-hash 0.2.0

Measured 2026-12-26. Harness: `examples/proving_ground.rs`
(`cargo run --release --example proving_ground`), deterministic inputs
`item-0` .. `item-19999`. Teaching toy only — must not protect anything;
these numbers measure throughput and algebraic consistency, not security.

## Thor (Jetson AGX Thor, aarch64, cargo 1.100.1)

```
n=20000 half=10000
hash_many_s=0.2358 per_item_us=11.79
split_hash_s=0.1961
multiset_build_merge_s=1.5580
multiset_subtract_s=0.5199
whole_hash_hex=708d1c39f8b3d0fa02dee8d128c8850f04f487222632b8120d9fe4b5acdb0670
checks=split_add_eq_whole,merge_eq_whole,subtract_eq_left ALL PASS
```

## ProArt cross-check (x86_64 WSL, cargo 1.93.1)

```
n=20000 half=10000
hash_many_s=0.1676 per_item_us=8.38
split_hash_s=0.1641
multiset_build_merge_s=1.1389
multiset_subtract_s=0.3968
whole_hash_hex=708d1c39f8b3d0fa02dee8d128c8850f04f487222632b8120d9fe4b5acdb0670
checks=split_add_eq_whole,merge_eq_whole,subtract_eq_left ALL PASS
```

Deterministic check: `whole_hash_hex` is byte-identical on both machines,
and split-add / merge / subtract identities hold at n=20000 on both.
`examples/basic.rs` combined hash also matched across machines:
`2e79907d3074fcab96081b959f2788e40471a39c59b19c39f522da84f07e0e7a`.
