<!-- Hold evidence binding; planned design only, no implementation claimed. -->

# Ownership

This file owns hold evidence binding under a named administrative scope.

# Does not own

This file does not own physical work, machinery actions, external messaging, posting or money transfer.

# Invariants

Pending hold may not be included in confirmed totals.

# Integration

~~~text
Scoped inventory owner or observation record
   ↓
Hold evidence binding
   ↓
Authorized administrative reviewer and projection reader
~~~

# Scalability

Read only relevant hold evidence by stable scope and cut with bounded pagination.

# Determinism

Keep exact identities, phase and original cutoff when recomputing hold evidence binding.

# Resource safety

Keep incomplete evidence explicitly unresolved without widening access or creating effects.

# Errors

UnqualifiedHoldEvidence, ScopeMismatch.

# Serialization

Serialize owner and cause references, status and snapshot independently from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Pending hold may not be included in confirmed totals. Confirm no physical, payment, or posting effects.
