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


## Broker transport receipts and contiguous qualified checkpoints

### Ownership

This file owns transport attempt evidence and advancement of a receipt-backed consumer checkpoint.

### Does not own

This file does not own authoritative consumer effects, financial outcomes, or authorization.

### Invariants

Legacy pod fan-out uses an exclusive auto-delete queue and no consumer ACK; it cannot prove durable replay. For a qualified consumer projection distinguish publisher confirmation, subscriber transport receipt and owner-applied receipt. Advance a per-subscriber contiguous checkpoint only across covered matching stream positions; a receipt past a gap is stored but cannot close it.

### Integration

~~~text
Broker observations and subscriber owner receipts
   ↓
Broker transport receipts and contiguous qualified checkpoints
   ↓
Reconciliation workers and catch-up readers
~~~

### Scalability

Page gap ranges and retained receipts; do not let service health imply a complete stream.

### Determinism

Pin qualified subscription generation, source partition/position and logical delivery identity across attempts.

### Resource safety

Use bounded retry queues; a publish or application with unknown outcome needs original identity lookup before retry.

### Errors

TransportOutcomeUnknown, ConsumerReceiptMissing, CheckpointGap.

### Serialization

Stream and subscription generation, partition/position, delivery and attempt ID, receipt kind and committed cut.

### Testing

**Proposed; NotRun.** Consumer commits 7 then loses ACK; repeat obtains original receipt once. Receipt 9 while 8 is missing leaves contiguous coverage at 7.


## Candidate 127: future-split facade boundary (NotRun)

Future broker interface catalogue retains declared connection/topology profiles and historical publication/consumer observation categories, without actual network or credentials. Existing flat broker.rs remains the sole active implementation root; existing public paths remain unchanged until separately reviewed migration.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1337): broker_capabilities.rs, broker_configuration.rs, broker_descriptor.rs, broker_registry.rs, connections/mod.rs, consumption/mod.rs, publication/mod.rs, topology/mod.rs.

**Proposed file-specific acceptance (NotRun).** P1 historical publication label lacks consumer result and topology profile T1/v2 has no connection evidence. Distinguish catalogue records, no send or connection.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the broker module surface contract for Events `broker`. The planned target `src/broker/mod.rs` appears in the [pinned master](../PLATFORM-EVENTS-DESIGN.md) at source line 1337.

### Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

### Invariants

Delivery is per qualified route and audience. Distinguish deferred, accepted by transport, handler-applied, rejected and outcome unknown. No implicit destination or recipient expansion on retry; current policy applies before external effect. Expose only declared child interfaces: `broker_capabilities.rs`, `broker_configuration.rs`, `broker_descriptor.rs`, `broker_registry.rs`, `connections/`, `consumption/`, `publication/`, `topology/`. Import does not render, publish, transmit or grant access. Keep the [existing flat module](broker.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized dispatch intent and configured provider bindings
   ↓
broker module surface
   ↓
transport attempt and independent consumer receipt review
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

### Scalability

No semantic limit is imposed on eligible broker module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `RouteUnqualified`, `TransportUnavailable`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `DeliveryId`, `OriginalEventId`, `AttemptId`, `RouteEdition`, `ProviderRef`, `TransportReceipt`, `ConsumerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [C](../EVENTS-ACCEPTANCE-156.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
