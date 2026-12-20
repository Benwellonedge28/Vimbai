<!-- Expiration evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns expiration evidence under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

An expired candidate cannot inflate committed quantity.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Expiration evidence
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant expiration evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing expiration evidence.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedExpirationEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: An expired candidate cannot inflate committed quantity. Confirm no physical, payment, or posting effects.
