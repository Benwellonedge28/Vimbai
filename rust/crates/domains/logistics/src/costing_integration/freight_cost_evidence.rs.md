<!-- Freight charge basis reference; planned design only, no implementation claimed. -->

# Ownership

This file owns freight charge basis reference at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Keep qualified rate USD2 and seven accepted exact, not USD20 from dispatch.

# Integration

~~~text
Scoped owner or historical logistics observation
   ↓
Freight charge basis reference
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed freight cost evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving freight charge basis reference.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedFreightCostEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Keep qualified rate USD2 and seven accepted exact, not USD20 from dispatch. Verify no physical, financial or external effect.
