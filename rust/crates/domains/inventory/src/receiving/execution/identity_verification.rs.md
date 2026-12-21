<!-- Compare exact receiving lot lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns compare exact receiving lot lineage for SupplierRef, LotId and scoped receiving evidence.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Matching lot amount insufficient if item or warehouse differ

# Integration

~~~text
Scoped SupplierRef, LotId and scoped receiving evidence
   ↓
Compare exact receiving lot lineage
   ↓
Authorized identity verification view
~~~

# Scalability

Index by scoped identity verification key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for identity verification.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, SupplierRef, LotId and scoped receiving evidence, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two equal lots in wrong warehouses fail readback.
