<!-- Owned and consigned evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns owned and consigned evidence at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Report three consigned units separately and never qualify against ten owned.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Owned and consigned evidence
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed ownership evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving owned and consigned evidence.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedOwnershipEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Report three consigned units separately and never qualify against ten owned. Verify no physical, financial or external effect.
