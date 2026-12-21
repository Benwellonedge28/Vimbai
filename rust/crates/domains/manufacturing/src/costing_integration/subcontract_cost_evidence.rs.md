<!-- Contract cost observation; planned design only, no implementation claimed. -->

# Ownership

This file owns contract cost observation at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Eight issued and six confirmed remain separate from invoiced or paid amount.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Contract cost observation
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed subcontract cost evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving contract cost observation.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedSubcontractCostEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Eight issued and six confirmed remain separate from invoiced or paid amount. Verify no physical, financial or external effect.
