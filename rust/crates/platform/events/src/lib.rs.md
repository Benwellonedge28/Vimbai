# lib.rs design contract

**Contract:** TRUST7-126 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Export qualified subscription and event surfaces without automatic effects or ownership.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EventTransportUnqualified refuses affected route. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-126-A1

Creating broker does not create event or notification. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Keep transport modules separate from business owners

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b35786f33f4d9d8772068194ac7f0501259c7c8b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Events facade

**Typed input and preconditions:** Requested capability, EventId and owner/transport receipt; pinned exports broker, bus, realtime and sockets..

**Required result:** Preserve module exports; publish typed advisory, originated and delivered states from appropriate evidence owners, prefer fault-isolated composition.

**Failure/no-effect boundary:** Facade exports alone prove no deployed broker, endpoint scheduling or business correctness.

**Acceptance cases (NotRun):**

- B111-05-A: Process-local mode works without configured broker and remains tagged no cross-pod evidence.
- B111-05-B: Bus event and claimed consumer effect with no domain confirmation remains unknown for that effect.
