<!-- Planned-to-observed work status comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns planned-to-observed work status comparison.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Absence of observations cannot be rendered as completed.

# Integration

~~~text
Qualified manufacturing evidence for planned actual
   ↓
Planned-to-observed work status comparison
   ↓
Scoped reconciliation reader
~~~

# Scalability

Read the scoped planned actual references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing planned actual and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing planned actual evidence.

# Errors

MissingPlannedActualEvidence, ScopeMismatch.

# Serialization

Encode planned-to-observed work status comparison with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Ten planned and eight complete show two outstanding.
