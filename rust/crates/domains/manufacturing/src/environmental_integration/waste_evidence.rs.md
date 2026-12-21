<!-- Scoped waste observation lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped waste observation lineage at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Do not extrapolate missing site values from valid zero site.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Scoped waste observation lineage
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed waste evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving scoped waste observation lineage.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedWasteEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Do not extrapolate missing site values from valid zero site. Verify no physical, financial or external effect.
