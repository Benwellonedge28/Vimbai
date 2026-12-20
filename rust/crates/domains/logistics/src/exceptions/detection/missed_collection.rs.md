<!-- Unverified pickup status; planned design only, no implementation claimed. -->

# Ownership

This file owns unverified pickup status under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

No carrier confirmation differs from a verified failed pickup.

# Integration

~~~text
Scoped logistics owner or observation record
   ↓
Unverified pickup status
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant missed collection evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing unverified pickup status.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedMissedCollectionEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: No carrier confirmation differs from a verified failed pickup. Confirm no physical, payment, or posting effects.
