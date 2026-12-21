<!-- Cost layer directory; planned design only, no implementation claimed. -->

# Ownership

This file owns cost layer directory at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Prior issue layer remains queryable by original ID after cost revision.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Cost layer directory
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed cost layer registry pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving cost layer directory.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedCostLayerRegistryEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Prior issue layer remains queryable by original ID after cost revision. Verify no physical, financial or external effect.
