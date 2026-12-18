# broker.rs design contract

**Contract:** TRUST7-124 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/broker.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Check routed event identity and scoped subscriber registration; separate queued, sent and acknowledged states.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EventDeliveryUnknown remains pending. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-124-A1

Delay receiver response and retain original event identity without duplicate dispatch. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Treat cross-pod fan-out as replaceable transport

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f38bab0c9dcb361c7dc882c02bc960f8bb6cfa07`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Broker adapter and local event store

**Typed input and preconditions:** Exact scoped EventId, observed binding/relay state and observed publish attempt; pinned per-pod queues, bounded backoff and store-first model..

**Required result:** Keep local persistence on broker failure, report actual cross-pod state and qualify catch-up by historical source cursor, not subscription start.

**Failure/no-effect boundary:** A live consumer or broker publish is not all-pod delivery, accepted effect or complete catch-up.

**Acceptance cases (NotRun):**

- B111-02-A: Broker outage leaves event stored and explicitly degraded fan-out.
- B111-02-B: Reconnect plus observed replay from original cursor restores coverage only when checked; merely consuming stays insufficient.
