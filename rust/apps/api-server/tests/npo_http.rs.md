# npo_http.rs design contract

**Contract:** TRUST11-016 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/npo_http.rs). Pinned source sampled (fd3ba9354ff61769030b9b481065f510d991bec7). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Qualify exact NPO context, local intent versus owner issuance and allowed projections.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

NpoProfileScopeMismatch does not enable different Book profile. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-016-A1

Valid organization succeeds only in its own scope, foreign control request refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Npo evidence regression fixture

### Ownership

This file owns isolated npo outcome verification and compatibility. Retain the existing compatibility behavior at pinned source line 144.

### Does not own

This file does not own production owner behavior, external actions, rollout readiness or authorization.

### Invariants

Net asset total is scoped to known active funds and compatible snapshot cutoff.

### Integration

~~~text
Pinned synthetic local owner and exact requested fixture scope
   ↓
Npo evidence regression fixture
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

**Proposed; NotRun.** Include exact active USD70, exclude inactive USD10, and if another active page missing mark result partial instead of definite USD70.
