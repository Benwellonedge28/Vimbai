<!-- Verify custody identity at frozen cut; planned design only, no implementation claimed. -->

# Ownership

This file owns verify custody identity at frozen cut.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Separate current warehouse from qualified custodian.

# Integration

~~~text
Qualified inventory evidence for custody reconciliation
   ↓
Verify custody identity at frozen cut
   ↓
Scoped reconciliation reader
~~~

# Scalability

Read the scoped custody reconciliation references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing custody reconciliation and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing custody reconciliation evidence.

# Errors

MissingCustodyReconciliationEvidence, ScopeMismatch.

# Serialization

Encode verify custody identity at frozen cut with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Two matching totals with swapped custodians yield unresolved rows.
