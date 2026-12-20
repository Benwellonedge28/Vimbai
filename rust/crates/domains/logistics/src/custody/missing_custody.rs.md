<!-- Missing custody observation; planned design only, no implementation claimed. -->

# Ownership

This file owns missing custody observation under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

One missing carton creates a case without return or refund.

# Integration

~~~text
Scoped logistics owner or observation record
   ↓
Missing custody observation
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant missing custody evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing missing custody observation.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedMissingCustodyEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: One missing carton creates a case without return or refund. Confirm no physical, payment, or posting effects.
