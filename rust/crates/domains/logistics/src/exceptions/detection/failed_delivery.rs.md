<!-- Delivery failure observation; planned design only, no implementation claimed. -->

# Ownership

This file owns delivery failure observation under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Missing-carton case does not erase earlier delivery receipt.

# Integration

~~~text
Scoped logistics owner or observation record
   ↓
Delivery failure observation
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant failed delivery evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing delivery failure observation.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedFailedDeliveryEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Missing-carton case does not erase earlier delivery receipt. Confirm no physical, payment, or posting effects.
