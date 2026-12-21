<!-- Snapshot-based reconciliation rollup; planned design only, no implementation claimed. -->

# Ownership

This file owns snapshot-based reconciliation rollup.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not combine totals across count and current cut.

# Integration

~~~text
Qualified inventory evidence for reconciliation summary
   ↓
Snapshot-based reconciliation rollup
   ↓
Scoped queries reader
~~~

# Scalability

Read the scoped reconciliation summary references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing reconciliation summary and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing reconciliation summary evidence.

# Errors

MissingReconciliationSummaryEvidence, ScopeMismatch.

# Serialization

Encode snapshot-based reconciliation rollup with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Show count variance minus two alongside live thirteen.
