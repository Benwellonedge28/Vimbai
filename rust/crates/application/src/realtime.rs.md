# realtime.rs design contract

**Contract:** TRUST8-029 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/application/src/realtime.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Coordinate authorized Book subscription using independent effect/store/transport ownership and revalidate before protected release.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RealtimeAuthorityChanged prevents payload and no new effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-029-A1

Revoke membership after enqueue; no delivery to prior listener. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Do not infer realtime delivery from calculation route

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `5b85f0690edd0d345bfcbeecce77d3d0a9ac72b9`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Application delegates calculations; portfolio/report owners qualify publication

**Typed input and preconditions:** Pinned pure delegation of NPV, IRR, depreciation and amortization; method revision, numeric inputs and scenario ID..

**Required result:** Preserve route semantics and pure no-write contract, labeling qualified mathematical result independently of worker schedule or bus delivery.

**Failure/no-effect boundary:** Realtime name does not imply subscription, journal or runtime alert. No duplicate arithmetic implementation in application facade.

**Acceptance cases (NotRun):**

- B111-09-A: Synthetic calculation returns compatible value with zero outbox and journal writes.
- B111-09-B: Expired or unsupported method on qualified route returns failure without registering background work.
