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
