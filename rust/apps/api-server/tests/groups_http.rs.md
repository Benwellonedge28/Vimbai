# groups_http.rs design contract

**Contract:** TRUST10-013 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/groups_http.rs). Pinned source sampled (35465562f932c7e4983be0e3a618d8d4bf7a82f9). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Check tenant-scoped group projection and membership/version authorization.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

GroupScopeRevoked not overridden by label. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-013-A1

Same group name across scopes cannot expose foreign membership. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Groups evidence regression fixture

### Ownership

This file owns isolated groups outcome verification and compatibility. Retain the existing compatibility behavior at pinned source line 91.

### Does not own

This file does not own production owner behavior, external actions, rollout readiness or authorization.

### Invariants

An unsupported group frequency returns explicit validation without overriding selected schedule.

### Integration

~~~text
Pinned synthetic local owner and exact requested fixture scope
   ↓
Groups evidence regression fixture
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

**Proposed; NotRun.** Submit unsupported frequency to synthetic owner; retain prior schedule, return refused, no auto-generated fallback dates.
