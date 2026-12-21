<!-- Anchored movement registry; planned design only, no implementation claimed. -->

# Ownership

This file owns anchored movement registry at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Stable scoped lookup recovers committed original key after lost reply.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Anchored movement registry
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed movement registry pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving anchored movement registry.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedMovementRegistryEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Stable scoped lookup recovers committed original key after lost reply. Verify no physical, financial or external effect.
