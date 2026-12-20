<!-- Cost allocation request view; planned design only, no implementation claimed. -->

# Ownership

This file owns cost allocation request view at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

A candidate is not persisted cost or ledger effect.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Cost allocation request view
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed cost allocation request pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving cost allocation request view.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedCostAllocationRequestEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: A candidate is not persisted cost or ledger effect. Verify no physical, financial or external effect.
