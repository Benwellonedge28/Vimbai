<!-- Requested quantity observation; planned design only, no implementation claimed. -->

# Ownership

This file owns requested quantity observation under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Six requested does not change on-hand or confirm a hold.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Requested quantity observation
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant reservation request evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing requested quantity observation.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedReservationRequestEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Six requested does not change on-hand or confirm a hold. Confirm no physical, payment, or posting effects.
