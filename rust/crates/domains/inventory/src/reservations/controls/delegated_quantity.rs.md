<!-- Delegated quantity reference; planned design only, no implementation claimed. -->

# Ownership

This file owns delegated quantity reference under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

A delegation for owned stock cannot count consigned stock.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Delegated quantity reference
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant delegated quantity evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing delegated quantity reference.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedDelegatedQuantityEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: A delegation for owned stock cannot count consigned stock. Confirm no physical, payment, or posting effects.
