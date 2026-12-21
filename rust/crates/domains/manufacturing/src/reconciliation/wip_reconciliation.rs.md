<!-- Operational work-in-progress status with independent cut; planned design only, no implementation claimed. -->

# Ownership

This file owns operational work-in-progress status with independent cut.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not value WIP or mark as posted from operational counts.

# Integration

~~~text
Qualified manufacturing evidence for wip reconciliation
   ↓
Operational work-in-progress status with independent cut
   ↓
Scoped reconciliation reader
~~~

# Scalability

Read the scoped wip reconciliation references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing wip reconciliation and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing wip reconciliation evidence.

# Errors

MissingWipReconciliationEvidence, ScopeMismatch.

# Serialization

Encode operational work-in-progress status with independent cut with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Eight complete and five accepted are both visible without Ledger proof.
