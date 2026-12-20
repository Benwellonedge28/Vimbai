<!-- Retain carrying amount without lifecycle inference; planned design only, no implementation claimed. -->

# Ownership

This file owns retain carrying amount without lifecycle inference for AssetId, approved cost basis and depreciation cut.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

No retirement, proceeds or posting from arithmetic

# Integration

~~~text
Scoped AssetId, approved cost basis and depreciation cut
   ↓
Retain carrying amount without lifecycle inference
   ↓
Authorized carrying amount view
~~~

# Scalability

Index scoped carrying amount and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous carrying amount unchanged.

# Serialization

Versioned scope, AssetId, approved cost basis and depreciation cut, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** At USD100 carrying value remain operational unless otherwise evidenced.
