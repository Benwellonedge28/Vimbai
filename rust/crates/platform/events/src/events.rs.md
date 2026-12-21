# events.rs design contract

**Contract:** TRUST7-125 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/events.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Carry term edition, original operation ID and owning provenance; event delivery does not establish financial effect.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EventSchemaUnsupported refuses missing critical semantics. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-125-A1

Equal correlation labels in two scopes remain distinct. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Bind event to owner effect and eligible subscription

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9f92a84ea3cb587419b38efb4333b9f07f62b102`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Event bus owns event record; originating domain alone attests effect

**Typed input and preconditions:** BookScope, OwnerEffectReceipt, EventId/type/version, payload digest and target subscription snapshot; pinned stores event before fan-out and preserves per-attempt records..

**Required result:** Maintain one scoped stored event and independently record each eligible attempt; version authenticated owner evidence before using event downstream for protected operation.

**Failure/no-effect boundary:** Neither store success nor transport failure proves any consumer effect. Events absent trusted originating receipts remain advisory to financial consumers.

**Acceptance cases (NotRun):**

- B111-01-A: Subscriber unavailable leaves event and immutable failed attempt without undoing source effect.
- B111-01-B: Two same-named events across distinct scopes do not resolve one another or share subscription.


## Durable publication and recoverable dispatch intent

### Ownership

This file owns same-scope event admission and the durable intent to dispatch.

### Does not own

This file does not own broker transport acknowledgments or downstream business completion.

### Invariants

Legacy publish accepts a supplied ID or allocates one. Qualified publish binds the caller's stable producer operation to one immutable accepted event and one recoverable dispatch intent. These records commit together or remain explicitly unresolved, never report delivered from a durable write. A second request under the same key with a different event body cannot publish.

### Integration

~~~text
Scoped producer intent
   ↓
Durable publication and recoverable dispatch intent
   ↓
Dispatch relay and original-operation lookup
~~~

### Scalability

Scan durable dispatch intent by owner checkpoint, not by respawning requests.

### Determinism

Freeze producer, scoped operation, event envelope revision and event identity; order reads by committed sequence.

### Resource safety

Use conditional owner admission and backpressure; no dispatch unrelated to an authorized confirmed intent.

### Errors

EventIdentityConflict, PublishOutcomeUnknown, RelayPending.

### Serialization

Producer/event/operation keys, schema and commit receipt, outbox identity and distinct attempt state.

### Testing

**Proposed; NotRun.** Lose response after an event and dispatch intent commit while broker is down. Lookup returns one durable event and pending relay; same-key changed data conflicts.


## Candidate 121: future-split facade boundary (NotRun)

This future infrastructure-event catalogue separates source record, delivery/subscription lifecycle observations, stream and consumer descriptors, transport and replay status labels, and publication evidence reference. Existing flat events.rs remains active and unmodified; reading the catalogue does not publish or infer business mutation or authority.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L2464): checkpoint_committed.rs, consumer_disconnected.rs, consumer_registered.rs, delivery_acknowledged.rs, delivery_attempted.rs, delivery_failed.rs, delivery_quarantined.rs, delivery_scheduled.rs, event_published.rs, event_rejected.rs, publication_binding.rs, replay_completed.rs, replay_started.rs, stream_created.rs, subscription_activated.rs, subscription_created.rs, subscription_revoked.rs, transport_degraded.rs, transport_recovered.rs.

**Proposed file-specific acceptance (NotRun).** An inert catalogue fixture has a stream creation record without event data, a delivery acknowledgement without independent consumer application, and a replay completion label with unknown effect. Every category remains distinct; zero new publication requests or changes to source records.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the events module surface contract for Events `events`. The future planned target `src/events/mod.rs` appears in the [pinned master](../PLATFORM-EVENTS-DESIGN.md) at source line 2464.

### Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

### Invariants

Maintain separate owner and destination approvals for cross-scope use. Event signals cannot grant rights, post, pay or execute unapproved workflow actions. Financial information carries exact unit/currency and original evidence independent of transport. Expose only declared child interfaces: `checkpoint_committed.rs`, `consumer_disconnected.rs`, `consumer_registered.rs`, `delivery_acknowledged.rs`, `delivery_attempted.rs`, `delivery_failed.rs`, `delivery_quarantined.rs`, `delivery_scheduled.rs`, `event_published.rs`, `event_rejected.rs`, `publication_binding.rs`, `replay_completed.rs`, `replay_started.rs`, `stream_created.rs`, `subscription_activated.rs`, `subscription_created.rs`, `subscription_revoked.rs`, `transport_degraded.rs`, `transport_recovered.rs`. Import does not render, publish, transmit or grant access. Keep the [existing flat module](events.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized external scope or source-domain fact owners
   ↓
events module surface
   ↓
bounded routed evidence descriptors
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

### Scalability

No semantic limit is imposed on eligible events module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `DisallowedExchange`, `SourceReceiptMissing`, `AudienceMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `SourceOwner`, `SubjectScope`, `EventId`, `ExchangeEdition`, `ProjectionPolicy`, `DomainReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [G](../EVENTS-ACCEPTANCE-156.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
