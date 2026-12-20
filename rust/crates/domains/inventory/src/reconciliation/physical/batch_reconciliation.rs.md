<!-- Tie per-batch observed positions to canonical records; planned design only, no implementation claimed. -->

# Ownership

This file owns tie per-batch observed positions to canonical records.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not join lots by displayed batch label only.

# Integration

~~~text
Qualified inventory evidence for batch reconciliation
   ↓
Tie per-batch observed positions to canonical records
   ↓
Scoped reconciliation reader
~~~

# Scalability

Read the scoped batch reconciliation references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing batch reconciliation and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing batch reconciliation evidence.

# Errors

MissingBatchReconciliationEvidence, ScopeMismatch.

# Serialization

Encode tie per-batch observed positions to canonical records with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Swap two matching-quantity lots and reject promotion.
