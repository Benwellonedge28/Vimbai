<!-- Administrative evidence locator; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence locator at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Missing linked release stays unknown, not inferred from a filename.

# Integration

~~~text
Scoped owner or historical logistics observation
   ↓
Administrative evidence locator
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed evidence reference pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving administrative evidence locator.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedEvidenceReferenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Missing linked release stays unknown, not inferred from a filename. Verify no physical, financial or external effect.
