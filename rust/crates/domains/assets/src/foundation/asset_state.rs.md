<!-- Separate physical service and value states; planned design only, no implementation claimed. -->

# Ownership

This file owns separate physical service and value states for AssetId and operational status evidence.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Residual measurement is not retirement confirmation

# Integration

~~~text
Scoped AssetId and operational status evidence
   ↓
Separate physical service and value states
   ↓
Authorized asset state view
~~~

# Scalability

Index scoped asset state and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous asset state unchanged.

# Serialization

Versioned scope, AssetId and operational status evidence, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** At USD100 residual keep asset in service unless retired independently.
