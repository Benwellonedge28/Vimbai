# absorption_costing_http.rs design contract

**Contract:** TRUST11-001 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/absorption_costing_http.rs). Pinned source sampled (436ed36f003f0f81953b80ba4af5bcf52c784c75). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Test exact authorized pool and driver units at costing boundary; retain allocated and residual separately.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CostingBasisUnqualified cannot drop remainder. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-001-A1

Allocation plus measured residual reconciles exactly to admitted pool. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Absorption costing http readback acceptance

### Ownership

This file owns the isolated compatibility checks for absorption costing http. The pinned source anchor is `rust/apps/api-server/tests/absorption_costing_http.rs`, line 70. Preserve its existing compatibility behavior.

### Does not own

This file does not own business writes, financial calculation policy, Accounting decisions, Ledger posting, or provider settlement.

### Invariants

Absorption computed on one denominator is not verified against another even if cost pool stays equal.

### Integration

~~~text
synthetic records and pinned owner outcomes
   ↓
Absorption costing http readback acceptance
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

**Proposed; NotRun.** Isolated application acceptance: Seed USD120/60 units in A so rate USD2; with B at 80 units retain A and use USD1.50 only for B.
