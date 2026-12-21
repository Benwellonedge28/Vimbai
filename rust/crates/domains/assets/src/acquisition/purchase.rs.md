<!-- Qualify ordinary purchase acquisition references; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify ordinary purchase acquisition references for PurchaseRef, AcceptedAssetEvidence and exact cost.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Vendor reference or matching journal text is not Ledger authority

# Integration

~~~text
Scoped PurchaseRef, AcceptedAssetEvidence and exact cost
   ↓
Qualify ordinary purchase acquisition references
   ↓
Authorized purchase view
~~~

# Scalability

Index scoped purchase and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous purchase unchanged.

# Serialization

Versioned scope, PurchaseRef, AcceptedAssetEvidence and exact cost, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Receipt accepted, posting remains unconfirmed.
