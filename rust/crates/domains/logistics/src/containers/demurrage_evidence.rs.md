<!-- Independent fee observation; planned design only, no implementation claimed. -->

# Ownership

This file owns independent fee observation at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Do not infer surcharge or payable from planned spaces or original dispatch count.

# Integration

~~~text
Scoped owner or historical logistics observation
   ↓
Independent fee observation
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed demurrage evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving independent fee observation.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedDemurrageEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Do not infer surcharge or payable from planned spaces or original dispatch count. Verify no physical, financial or external effect.
