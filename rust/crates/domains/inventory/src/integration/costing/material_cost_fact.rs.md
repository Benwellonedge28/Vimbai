<!-- Material value observation; planned design only, no implementation claimed. -->

# Ownership

This file owns material value observation at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Two returned units restore USD6 basis without journal effect assumption.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Material value observation
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed material cost fact pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving material value observation.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedMaterialCostFactEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Two returned units restore USD6 basis without journal effect assumption. Verify no physical, financial or external effect.
