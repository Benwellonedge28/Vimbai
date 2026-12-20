<!-- Scoped custodian identity; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped custodian identity under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Equal amounts under different custodians fail lineage comparison.

# Integration

~~~text
Scoped logistics owner or observation record
   ↓
Scoped custodian identity
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant custodian evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing scoped custodian identity.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedCustodianEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Equal amounts under different custodians fail lineage comparison. Confirm no physical, payment, or posting effects.
