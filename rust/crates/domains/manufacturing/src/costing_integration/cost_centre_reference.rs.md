<!-- Job cost centre scope mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns job cost centre scope mapping at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Equal amounts under different centres cannot qualify same handoff.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Job cost centre scope mapping
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed cost centre reference pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving job cost centre scope mapping.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedCostCentreReferenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Equal amounts under different centres cannot qualify same handoff. Verify no physical, financial or external effect.
