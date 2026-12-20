# audit_http.rs design contract

**Contract:** TRUST9-005 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/audit_http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Exercise scoped disclosure and owner evidence for accepted vs refused matters; no denied count/status leakage.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AuditHttpDisclosureRegression when foreign attempt inferred. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-005-A1

Allowed and denied records are distinct internally; foreign request reveals neither existence nor sensitive values. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Audit evidence regression fixture

### Ownership

This file owns isolated audit outcome verification and compatibility. Retain the existing compatibility behavior at pinned source line 231.

### Does not own

This file does not own production owner behavior, external actions, rollout readiness or authorization.

### Invariants

An absent sampling tolerance is not an inferred value and authorizes no sample.

### Integration

~~~text
Pinned synthetic local owner and exact requested fixture scope
   ↓
Audit evidence regression fixture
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

**Proposed; NotRun.** No tolerance with otherwise valid engagement returns explicit refusal, no synthetic sample outcome.
