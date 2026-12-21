<!-- Scoped stock trace report; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped stock trace report at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Recall lineage covers linked descendants but never merges unrelated batch.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Scoped stock trace report
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed traceability report pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving scoped stock trace report.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedTraceabilityReportEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Recall lineage covers linked descendants but never merges unrelated batch. Verify no physical, financial or external effect.
