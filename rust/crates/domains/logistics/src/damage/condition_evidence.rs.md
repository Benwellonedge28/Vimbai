<!-- Observed condition case reference; planned design only, no implementation claimed. -->

# Ownership

This file owns observed condition case reference at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

A damaged carton report opens evidence only, not write-off or refund.

# Integration

~~~text
Scoped owner or historical logistics observation
   ↓
Observed condition case reference
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed condition evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving observed condition case reference.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedConditionEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: A damaged carton report opens evidence only, not write-off or refund. Verify no physical, financial or external effect.
