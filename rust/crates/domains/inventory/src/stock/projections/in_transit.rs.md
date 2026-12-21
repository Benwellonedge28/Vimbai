<!-- Distinguish delivery from receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish delivery from receipt for DispatchProof, DeliveryEvidence and separate InventoryReceipt.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Transport delivery does not end Inventory pending status without owner evidence

# Integration

~~~text
Scoped DispatchProof, DeliveryEvidence and separate InventoryReceipt
   ↓
Distinguish delivery from receipt
   ↓
Authorized in transit view
~~~

# Scalability

Index by scoped in transit key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for in transit.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, DispatchProof, DeliveryEvidence and separate InventoryReceipt, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Transport shows delivered while receiving position remains unconfirmed.
