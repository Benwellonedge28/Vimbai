<!-- Shipment observation provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns shipment observation provenance at a scoped administrative cut.

# Does not own

This file does not own physical procedures, equipment operation, external dispatch, money movement or Ledger effects.

# Invariants

One authorized request does not prove actual pickup activity.

# Integration

~~~text
Scoped owner or historical logistics observation
   ↓
Shipment observation provenance
   ↓
Authorized reviewer and administrative evidence projection
~~~

# Scalability

Select bounded indexed shipment activity evidence pages at original scope and cut.

# Determinism

Preserve operation identity, source scope, approved revision and cutoff when resolving shipment observation provenance.

# Resource safety

Treat incomplete or contradictory evidence as unresolved without changing underlying records.

# Errors

UnqualifiedShipmentActivityEvidenceEvidence, ScopeMismatch.

# Serialization

Serialize owner refs, versioned evidence status and observation cut separately from display labels.

# Testing

**Proposed; NotRun.** Synthetic: One authorized request does not prove actual pickup activity. Verify no physical, financial or external effect.
