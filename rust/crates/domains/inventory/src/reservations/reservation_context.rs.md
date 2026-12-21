<!-- Scoped reservation context; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped reservation context under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Do not reuse availability evidence from a different Book or owner.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Scoped reservation context
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant reservation context evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing scoped reservation context.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedReservationContextEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Do not reuse availability evidence from a different Book or owner. Confirm no physical, payment, or posting effects.
