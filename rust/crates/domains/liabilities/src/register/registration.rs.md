<!-- Register distinct obligations once; planned design only, no implementation claimed. -->

# Ownership

This file owns register distinct obligations once for OperationId, ContractEdition and verified obligation set.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Admit scoped source identities once and preserve unrecognized status if needed

# Integration

~~~text
Scoped OperationId, ContractEdition and verified obligation set
   ↓
Register distinct obligations once
   ↓
Authorized registration view
~~~

# Scalability

Index scoped registration and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous registration unchanged.

# Serialization

Versioned scope, OperationId, ContractEdition and verified obligation set, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Replay C2 keeps L1 and L2 once each.
