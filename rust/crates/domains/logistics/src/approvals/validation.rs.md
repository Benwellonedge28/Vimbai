<!-- Evidence scope eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns evidence scope eligibility at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Independent release cannot substitute for wrong consignment approval.

# Integration

~~~text
Scoped owner or historical logistics observation
   ↓
Evidence scope eligibility
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed validation pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving evidence scope eligibility.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedValidationEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Independent release cannot substitute for wrong consignment approval. Verify no physical, financial or external effect.
