<!-- Canonical roundtrip evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the canonical roundtrip fixture-facing evidence and scoped result shape for wire. The pinned owner design declares `src/canonicalization/verification/canonical_roundtrip.rs` at line 1383.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Round trip a supported typed observation with missing optional quantity; the decoded missing marker must stay missing rather than becoming numeric zero.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Canonical roundtrip evidence contract
   ↓
The scoped evidence consumer and proposed regression harness
~~~

# Scalability

Use provisioned processing budgets; show unfinished coverage rather than changing a prior qualified record.

# Determinism

Freeze the scoped observation and owner version before comparing; stable identifiers distinguish original and later evidence.

# Resource safety

Use bounded safe Rust fixtures with isolated in-process resources and no live provider calls.

# Errors

Distinguish unsupported input, incomplete coverage, conflicting result and unavailable source evidence.

# Serialization

Keep stable record identity, scope, observed edition and explicit outcome separate; unknown does not encode success.

# Testing

**Proposed; NotRun.** Round trip a supported typed observation with missing optional quantity; the decoded missing marker must stay missing rather than becoming numeric zero.
