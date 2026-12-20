<!-- Validate cost and residual at initial cut; planned design only, no implementation claimed. -->

# Ownership

This file owns validate cost and residual at initial cut for AssetId, CostEvidence and ResidualBasis.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Missing residual provenance blocks qualified schedule only

# Integration

~~~text
Scoped AssetId, CostEvidence and ResidualBasis
   ↓
Validate cost and residual at initial cut
   ↓
Authorized initial measurement view
~~~

# Scalability

Index scoped initial measurement and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous initial measurement unchanged.

# Serialization

Versioned scope, AssetId, CostEvidence and ResidualBasis, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD1000 basis and USD100 residual remain distinct from salvage cash.
