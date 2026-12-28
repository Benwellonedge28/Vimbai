# events.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Events and those who listen for them.

| Rule | Where it is tested |
| --- | --- |
| Every subscription and event is counted | `every_subscription_and_event_is_counted_past_the_old_limits` |
| An event is sent to every subscription, not to the newest 500 | Not tested past 500; it reads with the same function |
| The lists of events and subscriptions are read page by page | Tested for alert rules, in the API tests |
| A budget variance and a fraud score are compared exactly, and one that cannot be read is refused | the tests of this file on the two alerts |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/platform/events/src/events.rs` to the master-planned future façade `rust/crates/platform/events/src/events/mod.rs` (master `rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:2464`). The current flat module remains the single active implementation. Current source SHA-256: `3601afe296fb08c4bae98cb870f6cb01a335422697203b4c2b2237adbaa6397e`, predecessor design SHA-256: `aae3096d5c076e3cdc75ce95b31fa2d72a011f32b243c2f79c30c506cece4f8d`. The current owner contract describes: Carry term edition, original operation ID and owning provenance; event delivery does not establish financial effect.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 19 of 19 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `events.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `EVENT` (L34), `SUBSCRIPTION` (L36), `DELIVERY` (L38), `EVENT_TYPES` (L41), `PRIORITIES` (L81), `publish` (L244), `publish_by_type` (L319), `bus_subscribe` (L342), `bus_subscriptions` (L384), `get_subscription` (L394), `delete_subscription` (L403), `bus_events` (L414), `bus_event` (L442), `event_deliveries` (L451), `event_types` (L468), `metrics` (L478), `trigger_journal_entry` (L496), `trigger_budget_variance` (L526), `trigger_transaction_flagged` (L553), `trigger_approval_requested` (L580), `health` (L607).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
events flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`event_published.rs.md`](events/event_published.rs.md) (SHA-256 `0f2b4e7c56c68e066847a4e117a5bdc37472294b2c96c816c153ff36b9f20728`).
- [`event_rejected.rs.md`](events/event_rejected.rs.md) (SHA-256 `d72dae4a081bd5e85791e8ae03f9faffc1e5281a76eaa5a5746e5591174b1454`).
- [`subscription_created.rs.md`](events/subscription_created.rs.md) (SHA-256 `100ea90930a199e13fa3de9a45ae7e3e078d96cf76b836a1465559c3a66d7bd0`).
- [`subscription_activated.rs.md`](events/subscription_activated.rs.md) (SHA-256 `152b9b3554fc7c29d5c11d52fdc7de113230bfbf22990fad0e99ae5544fbf25e`).
- [`subscription_revoked.rs.md`](events/subscription_revoked.rs.md) (SHA-256 `93bcfa2763533f1641f83922a268bb850338540e4652eb95f2bc203714c7890b`).
- [`delivery_scheduled.rs.md`](events/delivery_scheduled.rs.md) (SHA-256 `4d50c5eda180796d9e885a0962ebac0f18e62508b16c59b9d9eca2abee124fd6`).
- [`delivery_attempted.rs.md`](events/delivery_attempted.rs.md) (SHA-256 `76166758c5f8026088a1c68dcd921f0091712b44f1313b09d881f8cd2ba964d4`).
- [`delivery_acknowledged.rs.md`](events/delivery_acknowledged.rs.md) (SHA-256 `e4d7593ad8559014775ce42a5fda4c34821ebd30c770a14ce5a90bebaa9c46b9`).
- [`delivery_failed.rs.md`](events/delivery_failed.rs.md) (SHA-256 `7ef1e4f6d5f7b2d952b30c3727ba8671a8037745c995f65292b6546b98e3d469`).
- [`delivery_quarantined.rs.md`](events/delivery_quarantined.rs.md) (SHA-256 `fb8c64fe5ae50c04b97c0503d18eeb4e23ed42483bef48a33e97bbb6c3e0767f`).
- [`consumer_registered.rs.md`](events/consumer_registered.rs.md) (SHA-256 `097a6951668c2968b1fd2a9aa302a63cf20642646437f0284fa4a3d7fe0a65cc`).
- [`consumer_disconnected.rs.md`](events/consumer_disconnected.rs.md) (SHA-256 `36c2864cfbc7bfd7b11e0fb3be54884b43ab2f748cf6b90ecd3b8525f038e338`).
- [`checkpoint_committed.rs.md`](events/checkpoint_committed.rs.md) (SHA-256 `e4e000305c27705d8aef01c2b7ec1bdac5df4628dea6ead0b9a7c01082e06aba`).
- [`replay_started.rs.md`](events/replay_started.rs.md) (SHA-256 `c54fbde70a55afa8772bb33d26f58c5a6c1d7e209dd621b463bf882577d71678`).
- [`replay_completed.rs.md`](events/replay_completed.rs.md) (SHA-256 `50d51cfeea5d3e3d321b734d23f10ecb301a9abd88997334224817191ef02ab1`).
- [`transport_degraded.rs.md`](events/transport_degraded.rs.md) (SHA-256 `3f84d256bcda850fc227767187ac3c92f64fadab90b98f0be1f069a495ee5de6`).
- [`transport_recovered.rs.md`](events/transport_recovered.rs.md) (SHA-256 `90833eb1c05800e881a01f01d659c51d1ef51071f056ed46db429e3d7f5efe32`).
- [`stream_created.rs.md`](events/stream_created.rs.md) (SHA-256 `1010acc8861795a66623528efce79f51fae4993af6b89e8250a3352473c66cec`).
- [`publication_binding.rs.md`](events/publication_binding.rs.md) (SHA-256 `b32a5ba3a6d7b2ead309d5fb76adf8ee80544748757a213c0fe51347fda0bc52`).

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

**Proposed EXT142-FACADE-10169 (NotRun).** Compare the pinned `EVENT` declaration at source line 34 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `publishing_stores_the_event_and_tells_the_subscriber`, `a_failed_delivery_is_recorded_and_the_publish_still_stands`, `only_enabled_subscribers_of_that_type_are_told`, `a_subscription_must_name_a_type_the_bus_can_carry`, `the_trigger_endpoints_raise_priority_on_the_shipped_thresholds` No source migration, build, or runtime acceptance was performed.
