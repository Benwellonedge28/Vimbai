# pagination.rs design contract

**Contract:** TRUST8-012 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/pagination.rs). Pinned source sampled (5fc9d7e5d4875bfe90bd657102c41b4be2556cea). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Bind opaque token to current authorization, exact cut, query shape and stable order; fail explicit on invalid or expired tokens.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PageCursorMismatch refuses without widening or silently updating cut. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-012-A1

Apply old token under different Book or changed filter; no query data. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 109 readiness rider: Preserve cursor/array compatibility and explicit coverage

[Review scope](../../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `5fc9d7e5d4875bfe90bd657102c41b4be2556cea`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** API collection adapter and storage snapshot owner

**Typed input and preconditions:** BookScope, filter/ordering revisions, expected cut, position cursor, output media profile and budget; pinned opts into envelope and supports NDJSON..

**Required result:** Keep existing array and envelope wire surfaces; new protected read uses scoped versioned cursor and one cut for snapshot-dependent reports, with explicit partial or complete read.

**Failure/no-effect boundary:** No complete snapshot inferred from number of streamed lines or cursor presence. No silent scope changes across page requests.

**Acceptance cases (NotRun):**

- B109-02-A: Existing unpaged caller retains array behavior; typed client gets separately requested envelope.
- B109-02-B: Changing Book or expected snapshot between pages rejects qualified merge and yields no false completeness.


## API cursor version and scope-bound continuation

### Ownership

This file owns HTTP pagination shape and continuation admission.

### Does not own

This file does not own data store snapshot ownership, Book grants or numeric coercion.

### Invariants

Retain legacy opt-in cursor behavior and plain arrays. Qualified pagination binds continuation to the authenticated Book, exact filter/order and snapshot generation, checks live visibility, and refuses incompatible legacy cursors rather than silently restarting. Streaming and envelope modes share exact value serialization and coverage semantics.

### Integration

~~~text
Authorized collection query and accepted storage cursor
   ↓
API cursor version and scope-bound continuation
   ↓
HTTP envelope and streaming clients
~~~

### Scalability

Bound per-page I/O with explicit continuation; partial stream cannot claim exhaustion.

### Determinism

Pin forward position, ordered filter and generation, not offset alone.

### Resource safety

Use opaque scoped cursors, protect metadata upon denial and avoid converting Money to float.

### Errors

CursorScopeChanged, CursorEditionUnsupported, SnapshotExpired.

### Serialization

Versioned cursor and snapshot, covered-through token and exact decimal-string values.

### Testing

**Proposed; NotRun.** Read a long exact amount unchanged, then change Book scope. The prior continuation is refused without exposing any record or total.
