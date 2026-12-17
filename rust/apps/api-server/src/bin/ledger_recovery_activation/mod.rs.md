# mod.rs design contract

**Contract:** TRUST8-004 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/bin/ledger_recovery_activation/mod.rs). Pinned source sampled (180e6a72fff206256feaab6f6d1e8511563c331c). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Qualify candidate restore and expected authority generation at single isolated promotion gate; keep state private before verified accept.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecoveryActivationVersionStale retains existing active state. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-004-A1

Race two same-generation promotions and observe at most one known qualified winner. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Resolve exact backend target and unknown final link

[Review scope](../../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `180e6a72fff206256feaab6f6d1e8511563c331c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Activation adapter and store

**Typed input and preconditions:** Typed destination including backend identity, new path/schema, expected checkpoint and current approval; pinned Unix SQLite isolated publish and feature-gated Postgres separate paths..

**Required result:** Require created/committed isolated target and independent matching receipt. Post-publication response loss resolves original identity before any rerun.

**Failure/no-effect boundary:** Wrong backend, unsupported platform or unreadable destination never falls back to alternate target.

**Acceptance cases (NotRun):**

- B110-21-A: SQLite readback mismatch leaves final candidate absent.
- B110-21-B: After possible final link with lost acknowledgment, return Unknown until original exact target and receipt verified.
