<!-- Reservation expiry cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns reservation expiry cutoff under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Read original expiry under frozen policy and do not reinterpret by client time.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Reservation expiry cutoff
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant reservation expiry evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing reservation expiry cutoff.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedReservationExpiryEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Read original expiry under frozen policy and do not reinterpret by client time. Confirm no physical, payment, or posting effects.
