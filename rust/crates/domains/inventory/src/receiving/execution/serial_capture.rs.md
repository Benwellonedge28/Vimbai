<!-- Observed serial association; planned design only, no implementation claimed. -->

# Ownership

This file owns observed serial association under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Do not assign an observed serial to both accepted and rejected lines.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Observed serial association
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant serial capture evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing observed serial association.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedSerialCaptureEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Do not assign an observed serial to both accepted and rejected lines. Confirm no physical, payment, or posting effects.
