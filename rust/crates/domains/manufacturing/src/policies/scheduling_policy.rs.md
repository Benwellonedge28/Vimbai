<!-- Schedule interval policy binding; planned design only, no implementation claimed. -->

# Ownership

This file owns schedule interval policy binding at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Half-open adjacent windows remain nonoverlapping.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Schedule interval policy binding
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed scheduling policy pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving schedule interval policy binding.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedSchedulingPolicyEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Half-open adjacent windows remain nonoverlapping. Verify no physical, financial or external effect.
