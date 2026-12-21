<!-- Cost variance input basis; planned design only, no implementation claimed. -->

# Ownership

This file owns cost variance input basis at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Keep former USD3 and current USD4 distinct instead of obscuring comparison.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Cost variance input basis
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed variance input pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving cost variance input basis.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedVarianceInputEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Keep former USD3 and current USD4 distinct instead of obscuring comparison. Verify no physical, financial or external effect.
