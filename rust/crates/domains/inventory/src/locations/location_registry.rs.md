<!-- Historical warehouse location registry; planned design only, no implementation claimed. -->

# Ownership

This file owns historical warehouse location registry at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Rename preserves stable location key used by old movements.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Historical warehouse location registry
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed location registry pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving historical warehouse location registry.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedLocationRegistryEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Rename preserves stable location key used by old movements. Verify no physical, financial or external effect.
