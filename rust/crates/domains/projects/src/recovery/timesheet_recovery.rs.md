<!-- Recover approved time adjustment lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstruct approved time evidence and correction reference.

# Does not own

This file does not own altering Payroll records.

# Invariants

Original 24 hours and approved +2 hours remain distinct; no inferred paid result.

# Integration

~~~text
Timesheet proofs and source revisions
   ↓
Recover approved time adjustment lineage
   ↓
Time readiness projection
~~~

# Scalability

Verify per-source revision partitions.

# Determinism

Freeze original and correction cuts.

# Resource safety

Do not duplicate or replace original 24h.

# Errors

CorrectionUnknown.

# Serialization

Persist original and adjustment reference.

# Testing

**Proposed; NotRun.** Restore 24 plus delta2 with no payroll effect.
