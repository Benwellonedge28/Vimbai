<!-- Allocation evidence comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns allocation evidence comparison under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Consigned units cannot close an owned-stock shortfall.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Allocation evidence comparison
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant allocation validation evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing allocation evidence comparison.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedAllocationValidationEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Consigned units cannot close an owned-stock shortfall. Confirm no physical, payment, or posting effects.
