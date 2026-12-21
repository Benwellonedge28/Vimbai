<!-- Cost object scope association; planned design only, no implementation claimed. -->

# Ownership

This file owns cost object scope association at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Original return basis links to named cost object not current sale SKU.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Cost object scope association
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed cost object reference pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving cost object scope association.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedCostObjectReferenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Original return basis links to named cost object not current sale SKU. Verify no physical, financial or external effect.
