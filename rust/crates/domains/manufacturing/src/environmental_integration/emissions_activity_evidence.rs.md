<!-- Observed activity coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns observed activity coverage at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Missing activity remains incomplete and does not inherit another observed zero.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Observed activity coverage
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed emissions activity evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving observed activity coverage.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedEmissionsActivityEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Missing activity remains incomplete and does not inherit another observed zero. Verify no physical, financial or external effect.
