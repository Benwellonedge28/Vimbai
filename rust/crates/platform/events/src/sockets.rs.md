# sockets.rs design contract

**Contract:** TRUST7-128 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/sockets.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind current session and approved subscription; recheck permission before disclosures.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StreamScopeRevoked withholds payload. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-128-A1

Revocation between enqueue and output prevents delivery of protected content. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Differentiate process-local connection and durable read state

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `142cf77581848e119d2106f77052f6bd6b341202`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Runtime socket hub

**Typed input and preconditions:** ChannelScope, current admission generation, process instance and counters; pinned hub per process with channel-bound transient senders..

**Required result:** Mark scoped transport observations with process identity, discard unauthorized or stale listeners, and separate frames enqueued from end-device state.

**Failure/no-effect boundary:** Socket or relay count cannot establish remote receipt, replica convergence or cloud-wide completeness.

**Acceptance cases (NotRun):**

- B111-04-A: Two pods with two local clients each do not individually establish four authoritative applied states.
- B111-04-B: Closed connection pruned at relevant probe, with no claim previous queued data was applied.


## Candidate 128: source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/events/src/sockets.rs:33](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/src/sockets.rs#L33).

Pinned Hub owns process-local connection entries; local connection count cannot establish durable delivery or applied owner effect. Separation of connection, queue, acknowledgement and durable source observation must be preserved independently. Missing or inaccessible scope evidence cannot disclose protected payload, record existence, identifiers or counts. No live socket operation, credential or communication is specified.

**File-specific proposed acceptance (NotRun).** Synthetic C1 has historical connection marker and D1 queued label, no acknowledgement or durable owner result. C2 has unavailable scope evidence: public metadata excludes C2 without revealing extra count. D1 remains outcome unknown; no endpoint, real session, source mutation, message or data transfer takes place. No effect or access grant inferred.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/events/src/sockets.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/sockets.rs). Start at the pinned review anchor **struct Socket**, line 25; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 65 source observation at 2187ba166dcc (blob 142cf77581848e119d2106f77052f6bd6b341202): Pinned sockets exports hub and relay entry points.

Proposed qualified behavior: Scope admission before subscribing and on stale session branch; queued bytes and delivery states separate, no protected metadata leaks.

Revision 40 source observation at 2187ba166dcc (blob 142cf77581848e119d2106f77052f6bd6b341202): Socket registry and relay state are held in process memory.

Proposed protected behavior: Bind authorized scope and session generation to connection; disconnect or stop sending on revocation and bound pending queue with resync signal.

Revision 20, source observation at 2187ba166dcc (Git blob 142cf77581848e119d2106f77052f6bd6b341202): Hub.send counts successful channel sends; it has no client application receipt.

Proposed protected behavior: Apply explicit per-connection budgets, cancel a lagged subscription and offer scoped resume from a durable owner cursor. Keep session invalidation observable. Do not hold the registry guard across IO or backpressure waits.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Keep original identity and ordering; transport, job result and owner effect are independent.

## Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/platform/events/src/sockets.rs
   ↓
effect owner or authorized recovery reader
```

## Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

## Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

Versioned scoped identifiers and revisions; encode operation identity, attempt identity and proof type separately. Preserve missing and unknown states without materializing protected payloads in logs.

Protected representation: Only carry allowlisted notification metadata and an opaque scoped cursor. Sent and client-read stay separate.

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

## Testing

Proposed acceptance IDs ECX05, ECX06, ECX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs RQ12, RQ13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IE18, IE19 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1657 · rust/crates/platform/events/src/sockets.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/sockets.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/sockets.rs.md)

Source Git blob: 142cf77581848e119d2106f77052f6bd6b341202. Companion SHA-256: 7004af2789feba860a589c2c5e846cff4fe746296d6d5b125402b9151c58e651.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/Cargo.toml): vimbai_service_events. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct Socket, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/sockets.rs#L25)
- [struct Hub, L33](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/sockets.rs#L33)
- [fn new, L39](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/events/src/sockets.rs#L39)

Local test declarations located: 6; not executed by this card.

#### Implementation boundary

**Preserve:** Keep original identity and ordering; transport, job result and owner effect are independent.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

## Candidate 128: canonical future-split sockets facade (NotRun)

The [pinned owner tree](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1475) names these exact direct child descriptors: connections/mod.rs, delivery/mod.rs, membership/mod.rs, queues/mod.rs, socket_context.rs, socket_hub.rs, socket_identity.rs, socket_registry.rs. The active flat sockets.rs remains the only implementation root. The facade catalogue records opaque context, connection and membership labels, queue profile and historical handoff/ack evidence independently of authority, real connectivity or source effect. No nested competing Rust root or credential handling is specified.

**Proposed facade acceptance (NotRun).** A mock snapshot includes a historical membership observation, queue descriptor and delivery acknowledgement referencing one symbolic event, with independent application result absent. Keep descriptor categories separate, result unknown, no operation, no live delivery. All eight direct children have exact verified register hashes and the original flat source bytes remain unchanged.

### Archived future facade semantics preserved (historical; NotRun)

### Ownership

This file owns the sockets module surface contract for Events `sockets`. The planned target `src/sockets/mod.rs` appears in the [pinned master](../PLATFORM-EVENTS-DESIGN.md) at source line 1475.

### Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

### Invariants

Live socket receipt and UI observation do not prove domain application. Connection and stream authorization are refreshed; recipient scope, resume cursor and event identity survive deduplication. On overload defer or disconnect with explicit gap; no silent broadcast. Expose only declared child interfaces: `connections/`, `delivery/`, `membership/`, `queues/`, `socket_context.rs`, `socket_hub.rs`, `socket_identity.rs`, `socket_registry.rs`. Import does not render, publish, transmit or grant access. Keep the [existing flat module](sockets.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized connection and qualified scoped stream
   ↓
sockets module surface
   ↓
live client messages and bounded catch-up
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

### Scalability

No semantic limit is imposed on eligible sockets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ScopeRevoked`, `CursorInvalid`, `QueueExhausted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `SessionRef`, `Scope`, `SubscriptionRef`, `EventId`, `Cursor`, `QueueBudget`, `TransportOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [E](../EVENTS-ACCEPTANCE-156.md#e) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/platform/events/src/sockets.rs` to the master-planned future façade `rust/crates/platform/events/src/sockets/mod.rs` (master `rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md:1475`). The current flat module remains the single active implementation. Current source SHA-256: `c421867b20b98762a756aecd99874a341e3b582a23dd924879b37e31040cbc75`, predecessor design SHA-256: `13699654b37333eb29f2a72fd5420f94fa2769ce644003ea24de7af116aa39b0`. The current owner contract describes: Bind current session and approved subscription; recheck permission before disclosures.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 4 of 4 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `sockets.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `Hub` (L33), `new` (L39), `open` (L44), `close` (L55), `send` (L63), `channels` (L82), `total` (L91), `RelayState` (L107), `as_str` (L119), `Relay` (L131), `set` (L138), `state` (L150), `failed` (L160), `recovered` (L170), `received` (L177), `took_one` (L182), `last_error` (L186), `hub` (L195), `relay` (L200).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
sockets flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`socket_hub.rs.md`](sockets/socket_hub.rs.md) (SHA-256 `d3007f6baad06321dfeaa39950c0e342e6f0628bd7d30747504e2959bd0fdad6`).
- [`socket_identity.rs.md`](sockets/socket_identity.rs.md) (SHA-256 `7e48e1c46f6b7ff79f4f41f1004483b33b97248367291e0758fe4d7c7f9485ab`).
- [`socket_registry.rs.md`](sockets/socket_registry.rs.md) (SHA-256 `b3a5e5a9a84f8c53aa7ac628ec164e5f992445c7ffb80752b48f9f4941130b11`).
- [`socket_context.rs.md`](sockets/socket_context.rs.md) (SHA-256 `8fbce3f0ce322cf0a0d8cbfa5fd789fea3e83e6693ad01e8f940d4fd6e9109da`).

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

**Proposed EXT142-FACADE-10209 (NotRun).** Compare the pinned `Hub` declaration at source line 33 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_message_reaches_only_the_sockets_of_its_own_channel`, `every_socket_on_a_channel_is_written_to_and_counted`, `a_closed_socket_stops_being_counted_and_stops_receiving`, `a_peer_that_has_gone_is_dropped_on_the_next_write_rather_than_failing_it`, `the_relay_reports_what_it_is_doing`, `one_hub_is_shared_by_the_whole_process` No source migration, build, or runtime acceptance was performed.
