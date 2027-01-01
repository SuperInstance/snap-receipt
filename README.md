# snap-receipt

`snap-receipt` hashes a canonical `occupancy-snap` snapshot and refuses a later exclusive or rate claim whose snap digest does not match. The crate does not kill holders and does not emit a rate field.

`occupancy-snap` returns holder pids, ports, util, and ollama emptiness. A later process cannot cite that in-memory snap.

This is an independent crate. The library has no dependencies.

## Install

The library name is `snap_receipt`.

```rust
use snap_receipt::{cite, digest, ClaimKind, Holder, SnapView};

let snap_a = SnapView::with_holders(vec![Holder { pid: 2578, name: "queue".into() }]);
let snap_b = SnapView::with_holders(vec![Holder { pid: 2170, name: "python".into() }]);
assert_ne!(digest(&snap_a), digest(&snap_b));
assert!(cite(&digest(&snap_a), &snap_b, ClaimKind::Rate).is_err());
```

## Level 1 — canonical digest

Holders sort by pid. Unknown memory stays `unknown`. The digest is 64 lowercase hex digits.

## Level 2 — two pid sets, two digests

Different holder pid sets emit two digests.

## Level 3 — cite the same snap

A Rate claim against digest A, presented with snap B, refuses. A matching digest admits the claim record with no rate field.

## Level 4 — what a matching digest does not prove

A matching digest does not prove an exclusive GPU. It does not prove a rate. This crate does not kill holders.

## For agents

1. Copy the occupancy snap into `SnapView`.
2. Store `digest`.
3. On a later exclusive or rate claim, present the snap again.
4. On `DigestMismatch`, refuse the claim.
5. Do not kill holders. Do not emit a rate field.
6. Read [docs/guide.md](docs/guide.md) and [docs/agents.md](docs/agents.md).

## License

MIT OR Apache-2.0.
