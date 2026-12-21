<!-- Serial reservation scope; planned design only, no implementation claimed. -->

# Ownership

This file owns serial reservation scope under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

One eligible serial cannot qualify two simultaneously accepted reservations.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Serial reservation scope
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant serial allocation evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing serial reservation scope.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedSerialAllocationEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: One eligible serial cannot qualify two simultaneously accepted reservations. Confirm no physical, payment, or posting effects.
