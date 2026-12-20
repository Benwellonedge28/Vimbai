<!-- Bind operational active status; planned design only, no implementation claimed. -->

# Ownership

This file owns bind operational active status for AssetId, in-service signoff and effective date.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Scheduled value alone cannot activate or retire asset

# Integration

~~~text
Scoped AssetId, in-service signoff and effective date
   ↓
Bind operational active status
   ↓
Authorized activation view
~~~

# Scalability

Index scoped activation and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous activation unchanged.

# Serialization

Versioned scope, AssetId, in-service signoff and effective date, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Explicit in-service evidence can coexist with no Ledger posting.
