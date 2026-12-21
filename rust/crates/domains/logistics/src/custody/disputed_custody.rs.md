<!-- Disputed custody status; planned design only, no implementation claimed. -->

# Ownership

This file owns disputed custody status under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Swapping equivalent-count custodians remains disputed and blocks cutover.

# Integration

~~~text
Scoped logistics owner or observation record
   ↓
Disputed custody status
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant disputed custody evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing disputed custody status.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedDisputedCustodyEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Swapping equivalent-count custodians remains disputed and blocks cutover. Confirm no physical, payment, or posting effects.
