<!-- Expected revised run fence; planned design only, no implementation claimed. -->

# Ownership

This file owns verify exact expected current run edition.

# Does not own

This file does not own mutating closed prior outcome.

# Invariants

Late correction is separate; no adoption of stale replacement version or overwrite USD240.

# Integration

~~~text
Expected run revision and optional authorized correction
   ↓
Expected revised run fence
   ↓
Payroll write gate
~~~

# Scalability

Serialize conflicting claims per run.

# Determinism

Atomic version check and frozen source ledger-independent.

# Resource safety

No fallback to latest mutable version.

# Errors

StaleRunRevision, FinalisedRunImmutable.

# Serialization

Persist prior revision, expected version and next intent.

# Testing

**Proposed; NotRun.** Stale correction against advanced scope refuses effect.
