# lib.rs

**Contract:** TRUST5-114 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/src/lib.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Define the crate facade and public compatibility boundary; preserve existing symbols and separate staged from owner-confirmed outcomes when introducing editioned APIs.

## Boundary

Offline Sync owns staging and progress; domain owners confirm protected or financial effects.

## Failure

FacadeVersionUnsupported at an explicit negotiation boundary, never by silently reinterpreting legacy success.

## Acceptance fixture TRUST5-114-A1

Enumerate existing exported names from pinned source before cutover, compile one authorized legacy downstream qualification fixture plus new staged fixture.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 111 readiness rider: Keep generic sync separate from the protected financial chain

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `097bea9f66a2eed68de5f9ae1ca8ddd1ba1059a9`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Offline Sync facade and separate ledger owner

**Typed input and preconditions:** BookScope, transfer record family, device admission and receipt kind; pinned exposes Book sync and conflict modules..

**Required result:** Generic sync may update eligible scoped delivery state. Qualified journal outcomes require separate authority and replica receipts.

**Failure/no-effect boundary:** No global egress or posting from generic transfer.

**Acceptance cases (NotRun):**

- B111-18-A: Eligible encrypted entry updates transfer only.
- B111-18-B: Absent current membership returns scoped denial while history retained.
