<!-- Administrative priority label; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative priority label under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Priority order alone never admits a second conflicting reservation.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Administrative priority label
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant reservation priority evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing administrative priority label.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedReservationPriorityEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Priority order alone never admits a second conflicting reservation. Confirm no physical, payment, or posting effects.
