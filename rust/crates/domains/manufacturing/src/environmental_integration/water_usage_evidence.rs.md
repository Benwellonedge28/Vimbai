<!-- Meter evidence coverage view; planned design only, no implementation claimed. -->

# Ownership

This file owns meter evidence coverage view at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Missing and zero are not interchangeable for reporting.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Meter evidence coverage view
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed water usage evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving meter evidence coverage view.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedWaterUsageEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Missing and zero are not interchangeable for reporting. Verify no physical, financial or external effect.
