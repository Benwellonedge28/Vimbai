<!-- Reservation identity registry; planned design only, no implementation claimed. -->

# Ownership

This file owns reservation identity registry under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Two concurrent records against ten cannot both become six-unit confirmed holds.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Reservation identity registry
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant reservation registry evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing reservation identity registry.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedReservationRegistryEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Two concurrent records against ten cannot both become six-unit confirmed holds. Confirm no physical, payment, or posting effects.
