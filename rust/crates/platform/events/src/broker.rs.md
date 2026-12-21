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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/platform/events/src/broker.rs` to the master-planned future façade `rust/crates/platform/events/src/broker/mod.rs` (master `rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1337`). The current flat module remains the single active implementation. Current source SHA-256: `5094a405ac92da20beec2541724435eb0e8ca3061048e3e5c31ced4afd116733`, predecessor design SHA-256: `1bf837c5aaafa743dc653d05a1cb526646df20a80b77eac264c1b514ebba5c81`. The current owner contract describes: Check routed event identity and scoped subscriber registration; separate queued, sent and acknowledged states.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 4 of 4 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `broker.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `EXCHANGE` (L33), `ROUTING_KEY` (L36), `url_from_env` (L42), `url_from` (L49), `backoff` (L65), `start_consuming` (L79), `to_broker` (L216), `publish` (L249).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
broker flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`broker_descriptor.rs.md`](broker/broker_descriptor.rs.md) (SHA-256 `6597ac82b1c7f3b63a1ee2ddf388bea17c58cf7c67c8bef62a25cff2d5936ae0`).
- [`broker_registry.rs.md`](broker/broker_registry.rs.md) (SHA-256 `33d6789acd91da7de3dfe34b991fa52cde39085b52a47dfce39823cd1a27cce0`).
- [`broker_capabilities.rs.md`](broker/broker_capabilities.rs.md) (SHA-256 `d7d1fc9aa2f7331958b32954971673fa1f9fbc69afe93cf041c35c620e265d4e`).
- [`broker_configuration.rs.md`](broker/broker_configuration.rs.md) (SHA-256 `d69fd7560100947fc05a583b6f5bdcd4e37526bd121ad08f48b62d1e21fe7193`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-10168 (NotRun).** Compare the pinned `EXCHANGE` declaration at source line 33 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `the_wait_between_attempts_grows_and_is_capped`, `a_deployment_that_sets_nothing_asked_for_no_broker`, `an_explicit_url_wins_and_the_parts_are_assembled_when_it_is_absent`, `each_pod_listens_on_its_own_queue` No source migration, build, or runtime acceptance was performed.
