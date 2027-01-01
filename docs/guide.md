# snap-receipt guide

## Why a digest exists

`occupancy-snap` `snap()` returns holder pids, ports, util, and ollama emptiness in memory. A later process cannot cite that in-memory snap. `snap-receipt` hashes a canonical copy.

## Canonical form

Holders sort by pid. Ports sort by port number. Unknown memory stays `unknown` and is not rewritten as zero. Util `None` stays `unknown`.

## Cite

A later exclusive or rate claim names the digest and presents a snap. The presented snap must hash to that digest. Digest A with snap B refuses.

## No rate field

`CitePass` carries the digest and the claim kind. It has no rate field. A matching digest is not a measured rate.

## Holders stay running

This crate does not kill, pause, or renice a process. `kill_holders` refuses.

## Caller job

1. Take an occupancy snap with `occupancy-snap` or a synthetic snap.
2. Copy the fields into `SnapView`.
3. Store `digest`.
4. On a later claim, call `cite`.
