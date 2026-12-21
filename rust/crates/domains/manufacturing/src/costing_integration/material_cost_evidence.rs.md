<!-- Material usage cost evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns material usage cost evidence at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Ten issued differs from eight consumed, so costing cannot assume all issued consumed.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Material usage cost evidence
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed material cost evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving material usage cost evidence.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedMaterialCostEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Ten issued differs from eight consumed, so costing cannot assume all issued consumed. Verify no physical, financial or external effect.
