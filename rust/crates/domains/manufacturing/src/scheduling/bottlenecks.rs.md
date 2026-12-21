<!-- Scheduling bottleneck indicator; planned design only, no implementation claimed. -->

# Ownership

This file owns scheduling bottleneck indicator under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Expose overlapping requests with one qualified resource without resolving automatically.

# Integration

~~~text
Scoped manufacturing owner or observation record
   ↓
Scheduling bottleneck indicator
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant bottlenecks evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing scheduling bottleneck indicator.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedBottlenecksEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Expose overlapping requests with one qualified resource without resolving automatically. Confirm no physical, payment, or posting effects.
