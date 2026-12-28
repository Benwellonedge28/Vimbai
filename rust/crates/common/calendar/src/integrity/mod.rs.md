# integrity/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. No official list of holidays or other calendar data is taken from outside. The only outside data, the time zones, comes with the program.

# Ownership

This file owns the integrity module surface contract in Calendar `integrity`. Planned Rust target: `src/integrity/mod.rs`. See pinned [Calendar design](../../CALENDAR-DESIGN.md) at source line 897. This target is not implemented at the pin.

Exact planned placement: [pinned master](../../CALENDAR-DESIGN.md) at source line 897; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `canonical_representation`, `digest_reference`, `manifest_validation`, `signature_envelope`, `verifier`. Admission and mutation remain with their individual contracts. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

Reconciliation rule: Calendar integrity read facade retains independent owner-supplied evidence references, temporal edition and observed coverage without deciding cryptographic result. Direct child contracts: `canonical_representation.rs`, `digest_reference.rs`, `manifest_validation.rs`, `signature_envelope.rs`, `verifier.rs`.

# Integration

```text
Authorized published artifacts and established verification interfaces
   ↓
integrity module surface
   ↓
Calendar artifact admission
```

Keep exact input and edition metadata available for replay. Consult only explicit dependencies; no ambient clock, host locale or timezone for pure operations.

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

File-specific proposed acceptance (NotRun): Synthetic calendar dataset has matching manifest reference but signature evidence grade unavailable; return manifest metadata and unknown separate evidence grade, not whole-dataset qualified.

See [D140-F](../../CALENDAR-ACCEPTANCE-140.md#d140-f) (NotRun). Keep row count unchanged while corrupting one semantic reference; reject activation and preserve current readers. Assert the precise invariant above and check both prior and resulting committed state.
