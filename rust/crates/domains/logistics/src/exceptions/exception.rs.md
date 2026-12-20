<!-- Scoped exception record; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped exception record under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Create one case without generating outward actions.

# Integration

~~~text
Scoped logistics owner or observation record
   ↓
Scoped exception record
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant exception evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing scoped exception record.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedExceptionEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Create one case without generating outward actions. Confirm no physical, payment, or posting effects.
