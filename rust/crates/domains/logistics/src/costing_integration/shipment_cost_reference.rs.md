<!-- Shipment charge lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns shipment charge lineage at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

Same USD14 from different consignment cannot qualify this charge.

# Integration

~~~text
Scoped owner or historical logistics observation
   ↓
Shipment charge lineage
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed shipment cost reference pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving shipment charge lineage.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedShipmentCostReferenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: Same USD14 from different consignment cannot qualify this charge. Verify no physical, financial or external effect.
