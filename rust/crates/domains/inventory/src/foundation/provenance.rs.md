<!-- Preserve distinct operational evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve distinct operational evidence for SaleRef, DeliveryRef and InventoryReceipt.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Other owner status does not substitute Inventory evidence

# Integration

~~~text
Scoped SaleRef, DeliveryRef and InventoryReceipt
   ↓
Preserve distinct operational evidence
   ↓
Authorized provenance view
~~~

# Scalability

Index by scoped provenance key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for provenance.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, SaleRef, DeliveryRef and InventoryReceipt, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Synced till plus delivery with missing receipt is not moved stock.
