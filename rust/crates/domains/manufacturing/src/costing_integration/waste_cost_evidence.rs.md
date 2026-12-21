<!-- Waste cost observation reference; planned design only, no implementation claimed. -->

# Ownership

This file owns waste cost observation reference at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Verified zero observation must not be guessed from missing evidence.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Waste cost observation reference
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed waste cost evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving waste cost observation reference.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedWasteCostEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Verified zero observation must not be guessed from missing evidence. Verify no physical, financial or external effect.
