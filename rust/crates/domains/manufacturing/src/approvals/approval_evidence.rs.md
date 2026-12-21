<!-- Scoped work approval observation; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped work approval observation at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

A V1 approval fails after administrative scope changes to V2.

# Integration

~~~text
Scoped owner or historical manufacturing observation
   ↓
Scoped work approval observation
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed approval evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving scoped work approval observation.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedApprovalEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: A V1 approval fails after administrative scope changes to V2. Verify no physical, financial or external effect.
