# prefixed_addresses_http.rs design contract

**Contract:** TRUST11-021 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/prefixed_addresses_http.rs). Pinned source sampled (a9127d8ad785aaa292e54cc0cd3d9d2c9397556f). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Verify approved prefix changes routing, not authorization, scope or limits.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PrefixedRouteAmbiguous must refuse. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-021-A1

Canonical and approved alias produce same safe decisions for valid and denied users. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Prefixed addresses http readback acceptance

### Ownership

This file owns the isolated compatibility checks for prefixed addresses http. The pinned source anchor is `rust/apps/api-server/tests/prefixed_addresses_http.rs`, line 90. Preserve its existing compatibility behavior.

### Does not own

This file does not own business writes, financial calculation policy, Accounting decisions, Ledger posting, or provider settlement.

### Invariants

API prefix compatibility routes distinguish tax summary from reconciliation summary even when similar payload names appear.

### Integration

~~~text
Synthetic scope-specific input and qualified owner outcomes
   ↓
Prefixed addresses http readback acceptance
   ↓
Isolated assertions for the application readback
~~~

### Scalability

Use bounded synthetic cases and report incomplete scope rather than silently omitting records.

### Determinism

Pin source revision, business cutoff and identifiers. Compare exact values and stable identity without relying on actual wall clock.

### Resource safety

Use isolated test data and qualified in-process providers. Never invoke external effects or alter shared owner state.

### Errors

Distinguish source unavailable, bad evidence, and legitimate zero or empty results. Preserve owner-state distinctions when the fixture fails.

### Serialization

Compare exact values, explicit absence, owned statuses and scoped identifiers across the existing test boundary.

### Testing

**Proposed; NotRun.** Isolated application acceptance: Call both fixed isolated fixture addresses with same period but different scoped owners; compare endpoint shape and provenance, never alias equal totals.
