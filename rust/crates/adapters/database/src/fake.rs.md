# fake.rs design contract

**Contract:** TRUST6-008 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/fake.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Represent test-only semantics with explicit deterministic fault outcomes and declared limitations.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TestBackendCannotQualifyProduction cannot certify durability. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-008-A1

Injected exception covered by mock proves classification only, no portable durability claim. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Inert provider receipt-failure fixture evidence

### Ownership

This file owns deterministic simulated outcomes and provenance of test evidence.

### Does not own

This file does not own qualifying real provider durability or handling production records.

### Invariants

Legacy FakeGraph queues statements and fixture rows. New synthetic fault scenarios must explicitly model the transition before/after durable effect and retain fixture-only provenance. A replay test demonstrates logical behavior under its model, not filesystem, SQLite or PostgreSQL guarantees.

### Integration

~~~text
Synthetic operation and configured failure phase
   ↓
Inert provider receipt-failure fixture evidence
   ↓
Provider contract tests and test reports
~~~

### Scalability

Bound fixture scripts and fail explicitly on exhaustion so an empty fallback cannot accidentally pass.

### Determinism

Freeze inputs, fault phase and operation IDs; scripted order must reproduce one application.

### Resource safety

Use inert stores only, no real connections or business writes.

### Errors

FixtureScriptExhausted, UnexpectedEffectCount, ProviderQualificationNotRun.

### Serialization

Fixture version, scripted phase, observed logical effect count and simulated receipt status.

### Testing

**Proposed; NotRun.** Simulated commit then lost reply resolves original effect once; provider qualification remains NotRun even if fake test passes.
