# lib.rs design contract

**Contract:** TRUST8-027 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/wire/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Export compatible wire types and bounded interpretation, not scope, session or effect authority.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WireSemanticMappingMissing refuses dropped mandatory field. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-027-A1

Known message roundtrips and unsupported required context is explicitly declined. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Legacy float conversion stays outside exact wire envelopes

### Ownership

This file owns wire compatibility transform and typed exact representation.

### Does not own

This file does not own arithmetic or confirming committed ledger effects.

### Invariants

Retain recursive float conversion only for explicitly selected compatibility. Qualified schema preserves exact decimal field text and typed presence; reject unrepresentable scale before owner invocation rather than use float conversion.

### Integration

~~~text
Versioned envelope and selected profile
   ↓
Legacy float conversion stays outside exact wire envelopes
   ↓
Calculation and ledger interop
~~~

### Scalability

Stream values without coercing other fields on failure.

### Determinism

Pin profile and field ID mapping for repeatability.

### Resource safety

Use safe Rust and sanitized typed errors.

### Errors

PrecisionUnsupported, FieldTypeMismatch, ProfileRequired.

### Serialization

Profile and schema editions, exact decimal and presence tag.

### Testing

**Proposed; NotRun.** Long decimal survives alongside absent, null and zero; requested legacy profile remains separate.
