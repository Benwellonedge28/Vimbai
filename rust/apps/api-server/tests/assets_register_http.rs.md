# assets_register_http.rs design contract

**Contract:** TRUST11-007 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/assets_register_http.rs). Pinned source sampled (ff3180a7aabeea6da0a459487e0b11ef0df62e44). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Exercise immutable asset identity, source and revision independently from accounting posting.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetRegistrationConflict prohibits second effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-007-A1

Replay exact registration: same receipt and zero inferred journal movement. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Assets register http readback acceptance

### Ownership

This file owns the isolated compatibility checks for assets register http. The pinned source anchor is `rust/apps/api-server/tests/assets_register_http.rs`, line 86. Preserve its existing compatibility behavior.

### Does not own

This file does not own business writes, financial calculation policy, Accounting decisions, Ledger posting, or provider settlement.

### Invariants

Cutoff and held-day depreciation basis remain explicit and do not certify journal or physical retirement.

### Integration

~~~text
synthetic records and pinned owner outcomes
   ↓
Assets register http readback acceptance
   ↓
isolated test assertions for the scoped readback
~~~

### Scalability

Use bounded synthetic cases; pagination coverage is part of the assertions, not a production resource qualification.

### Determinism

Pin source revision, business cutoff and identifiers. Compare exact values and stable identity without relying on actual wall clock.

### Resource safety

Use isolated test data and qualified in-process providers. Never invoke external effects or alter shared owner state.

### Errors

Distinguish source unavailable, bad evidence, and legitimate zero or empty results. Preserve owner-state distinctions when the fixture fails.

### Serialization

Compare exact values, explicit absence, owned statuses and scoped identifiers across the existing test boundary.

### Testing

**Proposed; NotRun.** Isolated application acceptance: Compare mid-month and month-start acquisitions under same method; different held-day basis remains explicit, no posting receipt inferred.
