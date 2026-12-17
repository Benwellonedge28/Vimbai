# lib.rs design contract

**Contract:** TRUST9-027 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/store-move/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Separate source/target staging, verified parity and approved cutover authority. Protect original source until known exact result.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoreMoveAuthorityUnknown does not activate target. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-027-A1

Lose cutover response after possible effect: resolve exact original attempt, never open two writers. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Separate planning and parity from routing authority

[Review scope](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `a5d89f852eb6ad0a34f52fadde694166acf2c89d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Store Move owns staged copy evidence; deployment owner switches authorized routes.

**Typed input and preconditions:** MoveId, source/destination identity without credentials, Cut, KindCoverage, MappingRevision, EmptyReservation and DestinationGeneration.

**Required result:** Verify compatible capabilities and reserve logically isolated target under expected generation. Copy from one identified cut, read target back, prove full parity and return ReadyForActivation only; never switch traffic from this evidence alone.

**Failure/no-effect boundary:** Existing cutover and repeated dump do not bind one immutable cut; differences.empty is not completeness. Preserve legacy flags on compatibility path only.

**Acceptance cases (NotRun):**

- B105-01-A: Source advances from cut 100 to 101 after staging; activation cannot use proof for 100 until final covered cut is tested.
- B105-01-B: Another process changes target generation between planning and resume: no activation or extra target writes under stale reservation.
