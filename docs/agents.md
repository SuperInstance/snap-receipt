# snap-receipt agent contract

## Call

- `canonical(snap) -> String`
- `digest(snap) -> String`
- `cite(cited, snap, kind) -> Result<CitePass, ReceiptError>`
- `kill_holders() -> Result<(), &'static str>` always refuses
- `ClaimKind::Exclusive` and `ClaimKind::Rate`

The caller copies an occupancy snap. This crate does not read `nvidia-smi`.

## Success

`digest` is 64 lowercase hex digits of the canonical snap.

`Ok(CitePass)` means the presented snap hashed to the cited digest. The pass has no rate field.

## Failure

| Error | Meaning |
|---|---|
| `ReceiptError::DigestMismatch` | the presented snap did not match the cited digest |
| `ReceiptError::BadDigest` | the cited digest was not 64 lowercase hex digits |

On any error, emit no claim pass.

## Invariants

- Two snaps with different holder pid sets emit two digests.
- A Rate claim against digest A, presented with snap B, refuses.
- Unknown memory is not zero.
- This crate does not kill holders.
- This crate does not emit a rate field.

## Out of scope

Reading the live GPU, killing holders, measuring a rate, occupancy-tile spatial occupancy, and any exclusive NVFP4 window.

## Does not prove

A matching digest does not prove an exclusive GPU.

A matching digest does not prove a rate.

A digest does not prove that holders were left running by this crate's caller.

Unknown memory does not prove zero MiB.
