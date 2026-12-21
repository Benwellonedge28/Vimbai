<!-- Reservation lot attribution; planned design only, no implementation claimed. -->

# Ownership

This file owns reservation lot attribution under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

A batch with different owner cannot share a reservation solely by item label.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Reservation lot attribution
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant batch allocation evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing reservation lot attribution.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedBatchAllocationEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: A batch with different owner cannot share a reservation solely by item label. Confirm no physical, payment, or posting effects.
