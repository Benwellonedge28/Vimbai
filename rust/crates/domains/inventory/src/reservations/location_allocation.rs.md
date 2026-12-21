<!-- Location-specific qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns location-specific qualification under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Matching lot name at a different location cannot stand in for owned eligible units.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Location-specific qualification
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant location allocation evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing location-specific qualification.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedLocationAllocationEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Matching lot name at a different location cannot stand in for owned eligible units. Confirm no physical, payment, or posting effects.
