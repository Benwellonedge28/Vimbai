# realtime.rs design contract

**Contract:** TRUST7-127 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/realtime.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Page scoped observations with qualified cursor and coverage; declare gaps never silently advance.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RealtimeCoverageIncomplete prevents up-to-date claim. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-127-A1

Drop one event; next report identifies gap without invented completeness. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Bind bounded dedupe to authorization and scope

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `58a5dadee4f20b9081c31e3f650fdb6665272507`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Realtime last-mile transport

**Typed input and preconditions:** BookScope, subscription generation, event identity/type, trusted originating source, bounded dedupe profile; pinned normalizes Book and uses finite dedupe window..

**Required result:** Only scoped current eligible event reaches matching listeners; socket frame is an invalidation. Durable consumers use independent owner dedupe beyond in-memory window.

**Failure/no-effect boundary:** No Book inference for ambiguity on qualified path; local count is not client application acknowledgment or posting.

**Acceptance cases (NotRun):**

- B111-03-A: Same event ID twice to same eligible current channel within window delivers one invalidation.
- B111-03-B: Connection reset plus repeated frame still cannot repeat an already confirmed owner effect.


## Realtime reconnect with authorised snapshot coverage

### Ownership

This file owns delivery projection and generation-bound reconnect cursor.

### Does not own

This file does not own grant ownership, protected record mutation, or consumer persistence.

### Invariants

Legacy delivered_to counts socket enqueue from a bounded dedupe window. Qualified catch-up binds cursor to subscription, authorized scope, query and retained snapshot; resume only from last confirmed cursor. If required range fell outside retention return a rebaseline requirement, not empty success. Refresh recipient authority on continuation.

### Integration

~~~text
Durable event range, subscriber cursor and current scope
   ↓
Realtime reconnect with authorised snapshot coverage
   ↓
Socket reader or authorized catch-up client
~~~

### Scalability

Use capped pages and generation-specific cursors, not unbounded socket buffers or a business cap.

### Determinism

Freeze stream generation and confirmed source position; stale query or subscriber cut never silently advances.

### Resource safety

Fail closed on scope loss and disclose no protected metadata; cancel abandoned work promptly.

### Errors

CursorExpired, CursorScopeChanged, ReplayCoverageUnknown.

### Serialization

Opaque cursor, generation and complete covered-through position with explicit gap state.

### Testing

**Proposed; NotRun.** Socket reopens after ingesting 7 of 10; recover 8–10 once after rechecking scope. If the range expired require snapshot reset; revoked subscriber sees no event existence.


## Candidate 127: future-split facade boundary (NotRun)

Future realtime catalogue preserves context, event/message, continuity and historical delivery observations independently of source business effect or actual sessions. Existing flat realtime.rs remains the sole active implementation root; existing public paths remain unchanged until separately reviewed migration.

Exact direct children from the [owner master](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L1429): continuity/mod.rs, distribution/mod.rs, ingestion/mod.rs, realtime_context.rs, realtime_event.rs, realtime_message.rs, statistics/mod.rs.

**Proposed file-specific acceptance (NotRun).** E1 received label with unknown consumer application; continuity marker missing. Keep evidence fields distinct, no network or processing.

### Archived future module semantics retained; proposed only

### Ownership

This file owns the realtime module surface contract for Events `realtime`. The planned target `src/realtime/mod.rs` appears in the [pinned master](../PLATFORM-EVENTS-DESIGN.md) at source line 1429.

### Does not own

This file does not own source business mutations, Accounting recognition, Ledger commitment, settlement, identity grants or the independent consumer effect. Transport evidence cannot change those states.

### Invariants

Live socket receipt and UI observation do not prove domain application. Connection and stream authorization are refreshed; recipient scope, resume cursor and event identity survive deduplication. On overload defer or disconnect with explicit gap; no silent broadcast. Expose only declared child interfaces: `continuity/`, `distribution/`, `ingestion/`, `realtime_context.rs`, `realtime_event.rs`, `realtime_message.rs`, `statistics/`. Import does not render, publish, transmit or grant access. Keep the [existing flat module](realtime.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized connection and qualified scoped stream
   ↓
realtime module surface
   ↓
live client messages and bounded catch-up
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

### Scalability

No semantic limit is imposed on eligible realtime module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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
