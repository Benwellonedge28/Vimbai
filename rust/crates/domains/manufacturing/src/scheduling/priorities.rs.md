<!-- Schedule priority projection; planned design only, no implementation claimed. -->

# Ownership

This file owns schedule priority projection under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

An earlier administrative priority does not grant capacity ownership.

# Integration

~~~text
Scoped manufacturing owner or observation record
   ↓
Schedule priority projection
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant priorities evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing schedule priority projection.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedPrioritiesEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: An earlier administrative priority does not grant capacity ownership. Confirm no physical, payment, or posting effects.
