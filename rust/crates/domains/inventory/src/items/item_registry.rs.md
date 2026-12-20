<!-- Inventory item identity listing; planned design only, no implementation claimed. -->

# Ownership

This file owns inventory item identity listing at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Two stable keys can present the same barcode without merging.

# Integration

~~~text
Scoped owner or historical inventory observation
   ↓
Inventory item identity listing
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed item registry pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving inventory item identity listing.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedItemRegistryEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Two stable keys can present the same barcode without merging. Verify no physical, financial or external effect.
