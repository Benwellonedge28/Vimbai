<!-- Compare origin and destination custody by stock identifier; planned design only, no implementation claimed. -->

# Ownership

This file owns compare origin and destination custody by stock identifier.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Equal aggregate amounts cannot validate switched lots.

# Integration

~~~text
Qualified inventory evidence for transfer reconciliation
   ↓
Compare origin and destination custody by stock identifier
   ↓
Scoped reconciliation reader
~~~

# Scalability

Read the scoped transfer reconciliation references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing transfer reconciliation and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing transfer reconciliation evidence.

# Errors

MissingTransferReconciliationEvidence, ScopeMismatch.

# Serialization

Encode compare origin and destination custody by stock identifier with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Identical totals with two swapped lot IDs block.
