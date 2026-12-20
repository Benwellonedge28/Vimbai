<!-- Comparison of authorized posting proof and work-related account references; planned design only, no implementation claimed. -->

# Ownership

This file owns comparison of authorized posting proof and work-related account references.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

A persisted cost line is not a journal.

# Integration

~~~text
Qualified manufacturing evidence for accounting reconciliation
   ↓
Comparison of authorized posting proof and work-related account references
   ↓
Scoped reconciliation reader
~~~

# Scalability

Read the scoped accounting reconciliation references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing accounting reconciliation and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing accounting reconciliation evidence.

# Errors

MissingAccountingReconciliationEvidence, ScopeMismatch.

# Serialization

Encode comparison of authorized posting proof and work-related account references with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** One cost line and no posting receipt shows posting unverified.
