<!-- Partial release observation; planned design only, no implementation claimed. -->

# Ownership

This file owns partial release observation under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Releasing two of six leaves four still reserved without stock receipt.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Partial release observation
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant partial release evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing partial release observation.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedPartialReleaseEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Releasing two of six leaves four still reserved without stock receipt. Confirm no physical, payment, or posting effects.
