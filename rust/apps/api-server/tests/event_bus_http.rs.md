# event_bus_http.rs design contract

**Contract:** TRUST9-009 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/event_bus_http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify owner-authorized durable event identity and separately scoped cursor; rejected transaction produces no committed event.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EventHttpCommitEvidenceMissing cannot qualify delivery as effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-009-A1

Interrupt after app commit before event and replay same id; one logical event. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Retain compatibility fan-out while testing exact persisted effects

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `bdb989053e53fc0040ab724ee270ac57c81cd893`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API event qualification suite

**Typed input and preconditions:** Pinned routes and synthetic publish, eligible subscription and attempt log fixtures; candidate scope and stored evidence references..

**Required result:** Require independent event/attempt readbacks and verify intended observer vs effect status in separate tests.

**Failure/no-effect boundary:** HTTP 2xx or work in fake transport does not certify broker or consumer deployment.

**Acceptance cases (NotRun):**

- B111-07-A: Fixture proves store succeeds while delivery mock is unavailable and attempts stay independently visible.
- B111-07-B: Synthetic other Book read cannot observe first Book's attempt evidence.
