<!-- Resolve dated asset class mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve dated asset class mapping for AssetClassId, policy edition and source key.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Retain old class even when display names change

# Integration

~~~text
Scoped AssetClassId, policy edition and source key
   ↓
Resolve dated asset class mapping
   ↓
Authorized asset classes view
~~~

# Scalability

Index scoped asset classes and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous asset classes unchanged.

# Serialization

Versioned scope, AssetClassId, policy edition and source key, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Renamed equipment class does not rewrite owner-linked positions.
