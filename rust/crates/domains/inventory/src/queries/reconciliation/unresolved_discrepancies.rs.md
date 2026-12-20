<!-- Unresolved cases exposed by exact scope; planned design only, no implementation claimed. -->

# Ownership

This file owns unresolved cases exposed by exact scope.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Unresolved receipt does not imply closed discrepancy.

# Integration

~~~text
Qualified inventory evidence for unresolved discrepancies
   ↓
Unresolved cases exposed by exact scope
   ↓
Scoped queries reader
~~~

# Scalability

Read the scoped unresolved discrepancies references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing unresolved discrepancies and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing unresolved discrepancies evidence.

# Errors

MissingUnresolvedDiscrepanciesEvidence, ScopeMismatch.

# Serialization

Encode unresolved cases exposed by exact scope with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Keep count mismatch visible until approved resolution receipt.
