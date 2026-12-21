# bank_relationship_http.rs design contract

**Contract:** TRUST10-006 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/bank_relationship_http.rs). Pinned source sampled (8359351b63394c5dc8f1ef3046f1a111569e9583). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Check scope/consent current authorization before exposing exact provider links.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankConsentRevoked withholds linked identifiers and writes. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-006-A1

Revoke between lookups; second cannot reveal protected references. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Bank relationship http readback acceptance

### Ownership

This file owns the isolated compatibility checks for bank relationship http. The pinned source anchor is `rust/apps/api-server/tests/bank_relationship_http.rs`, line 134. Preserve its existing compatibility behavior.

### Does not own

This file does not own business writes, financial calculation policy, Accounting decisions, Ledger posting, or provider settlement.

### Invariants

Stable Bank and service IDs prevent duplicate page counting and keep equal display labels distinct.

### Integration

~~~text
synthetic records and pinned owner outcomes
   ↓
Bank relationship http readback acceptance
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

**Proposed; NotRun.** Isolated application acceptance: Two banks with same label and one duplicated service row yield two banks and one service; settlement remains unproven.
