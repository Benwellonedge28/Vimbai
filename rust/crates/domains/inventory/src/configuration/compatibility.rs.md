<!-- Stock configuration compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns stock configuration compatibility at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Equal totals with different lot mappings do not validate a migration.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Stock configuration compatibility
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed compatibility pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving stock configuration compatibility.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedCompatibilityEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Equal totals with different lot mappings do not validate a migration. Verify no physical, financial or external effect.
