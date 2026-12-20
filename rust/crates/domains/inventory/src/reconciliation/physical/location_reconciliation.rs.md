<!-- Validate location-position mapping against expected IDs; planned design only, no implementation claimed. -->

# Ownership

This file owns validate location-position mapping against expected IDs.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

No reconciliation by quantity alone.

# Integration

~~~text
Qualified inventory evidence for location reconciliation
   ↓
Validate location-position mapping against expected IDs
   ↓
Scoped reconciliation reader
~~~

# Scalability

Read the scoped location reconciliation references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing location reconciliation and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing location reconciliation evidence.

# Errors

MissingLocationReconciliationEvidence, ScopeMismatch.

# Serialization

Encode validate location-position mapping against expected IDs with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Equal locations with exchanged lot IDs fail.
