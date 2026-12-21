<!-- Inert transfer-offer observation; planned design only, no implementation claimed. -->

# Ownership

This file owns inert transfer-offer observation under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

An offer does not establish a trip or pickup.

# Integration

~~~text
Scoped logistics owner or observation record
   ↓
Inert transfer-offer observation
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant transfer offer evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing inert transfer-offer observation.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedTransferOfferEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: An offer does not establish a trip or pickup. Confirm no physical, payment, or posting effects.
