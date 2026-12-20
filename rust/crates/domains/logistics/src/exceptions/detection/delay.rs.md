<!-- Stale tracking and delay distinction; planned design only, no implementation claimed. -->

# Ownership

This file owns stale tracking and delay distinction under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Outdated location displays stale rather than definite delivery.

# Integration

~~~text
Scoped logistics owner or observation record
   ↓
Stale tracking and delay distinction
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant delay evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing stale tracking and delay distinction.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedDelayEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Outdated location displays stale rather than definite delivery. Confirm no physical, payment, or posting effects.
