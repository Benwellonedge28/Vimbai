# cache_http.rs design contract

**Contract:** TRUST10-008 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/cache_http.rs). Pinned source sampled (bce9d782d117b641a20eed9496b38d5e004dc025). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Test scoped projection version and current admission on cache hit.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CachedScopeStale returns no data and no implied role. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-008-A1

Populate cache then revoke session access; cache cannot return old row. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Cache evidence regression fixture

### Ownership

This file owns isolated cache outcome verification and compatibility. Retain the existing compatibility behavior at pinned source line 63.

### Does not own

This file does not own production owner behavior, external actions, rollout readiness or authorization.

### Invariants

Cached, expired and verified missing owner states remain distinct under a controlled clock.

### Integration

~~~text
Pinned synthetic local owner and exact requested fixture scope
   ↓
Cache evidence regression fixture
   ↓
Independent UI or endpoint regression evidence
~~~

### Scalability

Bound fixtures and preserve distinct evidence across configured batch sizes; no business semantic cardinality limit.

### Determinism

Freeze synthetic owner, exact input order, identity and checkpoint.

### Resource safety

Use local fixture-only substitutes and release handles; never write production or contact external destinations.

### Errors

Keep missing, rejected, partial, externally unobserved and successful states distinct.

### Serialization

Record exact typed inputs, declared basis, compatibility and expected versus observed results.

### Testing

**Proposed; NotRun.** At T0 entry available, after declared TTL report Expired and no claim that source item was removed.
