<!-- Condition observation reference; planned design only, no implementation claimed. -->

# Ownership

This file owns condition observation reference under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Condition report does not automatically accept or write off a unit.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Condition observation reference
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant condition capture evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing condition observation reference.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedConditionCaptureEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Condition report does not automatically accept or write off a unit. Confirm no physical, payment, or posting effects.
