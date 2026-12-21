<!-- Actual cost receipt reference; planned design only, no implementation claimed. -->

# Ownership

This file owns actual cost receipt reference at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Qualified cost line remains separate from stale aggregate.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Actual cost receipt reference
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed actual cost reference pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving actual cost receipt reference.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedActualCostReferenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Qualified cost line remains separate from stale aggregate. Verify no physical, financial or external effect.
