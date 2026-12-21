<!-- Confirmed reservation projection; planned design only, no implementation claimed. -->

# Ownership

This file owns confirmed reservation projection under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Show at most one qualified six against ten; competing hold is separate.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Confirmed reservation projection
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant confirmation evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing confirmed reservation projection.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedConfirmationEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Show at most one qualified six against ten; competing hold is separate. Confirm no physical, payment, or posting effects.
