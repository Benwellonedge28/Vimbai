<!-- Retain retirement disposition as separate state; planned design only, no implementation claimed. -->

# Ownership

This file owns retain retirement disposition as separate state for AssetState, QualifiedRetirement and expected version.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Do not equate operational retirement with settled or derecognized

# Integration

~~~text
Scoped AssetState, QualifiedRetirement and expected version
   ↓
Retain retirement disposition as separate state
   ↓
Authorized state machine view
~~~

# Scalability

Index scoped state machine and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous state machine unchanged.

# Serialization

Versioned scope, AssetState, QualifiedRetirement and expected version, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Retired with quote only stays financially unconfirmed.
