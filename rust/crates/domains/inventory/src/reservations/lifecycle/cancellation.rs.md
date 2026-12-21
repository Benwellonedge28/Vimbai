<!-- Cancellation observation; planned design only, no implementation claimed. -->

# Ownership

This file owns cancellation observation under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

A cancellation consumes only original reservation scope and does not change stock count.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Cancellation observation
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant cancellation evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing cancellation observation.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedCancellationEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: A cancellation consumes only original reservation scope and does not change stock count. Confirm no physical, payment, or posting effects.
