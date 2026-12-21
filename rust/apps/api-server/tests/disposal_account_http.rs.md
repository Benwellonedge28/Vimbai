# disposal_account_http.rs design contract

**Contract:** TRUST11-012 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/disposal_account_http.rs). Pinned source sampled (9c355785a4a17371bc321e495a96d982eb7fa154). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Test approved disposition and exact asset/accounting basis under owner guards.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DisposalRevisionStale prohibits posting or rewriting history. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-012-A1

Concurrent asset change invalidates prepared disposal. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Disposal Account evidence regression fixture

### Ownership

This file owns isolated disposal account outcome verification and compatibility. Retain the existing compatibility behavior at pinned source line 143.

### Does not own

This file does not own production owner behavior, external actions, rollout readiness or authorization.

### Invariants

Disposal listing filters are a read selection and cannot synthesize ownership or posting evidence.

### Integration

~~~text
Pinned synthetic local owner and exact requested fixture scope
   ↓
Disposal Account evidence regression fixture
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

**Proposed; NotRun.** Seed two records with same displayed amount and different scoped asset IDs; ask for A and return only A with original provenance.
