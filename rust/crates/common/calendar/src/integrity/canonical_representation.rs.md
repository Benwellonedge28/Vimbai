# integrity/canonical_representation.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No official list of holidays or other calendar data is taken from outside. The only outside data, the time zones, comes with the program.

<!-- Calendar canonical representation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the canonical representation contract in Calendar `integrity`. Planned Rust target: `src/integrity/canonical_representation.rs`. See pinned Calendar design at source line 892. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use approved wire profile and deterministic representation for interoperability; no bespoke primitive. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Authorized published artifacts and established verification interfaces
   ↓
Calendar canonical representation contract
   ↓
Calendar artifact admission
~~~

# Scalability

No semantic limit is imposed on eligible integrity records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by snapshot edition, authorized namespace and stable definition identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Validate in isolated staged state with bounded decoding; only a fully qualified durable edition can activate.

# Errors

Use typed SourceUnapproved / ConflictingDefinition / SnapshotMissing / ActivationBlocked outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `artifact_ref`, `schema`, `declared_digest`, `signature_ref`, `decision`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Staged activation, reproducibility and approved artifact integrity (NotRun).** Prepare a candidate Calendar dataset with same row count as current but an unresolved timezone reference; block activation even with successful artifact integrity validation. An approved edition only becomes active after complete validation. Readers pinned to old edition reproduce original dates even after publication; new calls use explicit selected edition. Inject interruption immediately before/after active pointer change and reconcile original operation without duplicating update. Verify the canonical representation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
