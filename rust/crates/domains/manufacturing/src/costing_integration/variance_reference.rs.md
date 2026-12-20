<!-- Variance observation state; planned design only, no implementation claimed. -->

# Ownership

This file owns variance observation state at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Missing an observation is unresolved even if another is verified zero.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Variance observation state
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed variance reference pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving variance observation state.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedVarianceReferenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Missing an observation is unresolved even if another is verified zero. Verify no physical, financial or external effect.
