<!-- Batch identity catalogue; planned design only, no implementation claimed. -->

# Ownership

This file owns batch identity catalogue at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Hold one recalled batch without conflating same-item unrelated batch.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Batch identity catalogue
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed batch registry pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving batch identity catalogue.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedBatchRegistryEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Hold one recalled batch without conflating same-item unrelated batch. Verify no physical, financial or external effect.
