<!-- Migration lot identity comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns migration lot identity comparison at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Two warehouses with equal counts and wrong lot identities fail validation.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Migration lot identity comparison
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed migration validation pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving migration lot identity comparison.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedMigrationValidationEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Two warehouses with equal counts and wrong lot identities fail validation. Verify no physical, financial or external effect.
