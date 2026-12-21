<!-- Link external cash evidence and qualified allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns link external cash evidence and qualified allocation for ExternalReceipt, exact component splits and original operation.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Do not mark full obligation settled based on payment alone

# Integration

~~~text
Scoped ExternalReceipt, exact component splits and original operation
   ↓
Link external cash evidence and qualified allocation
   ↓
Authorized settlement view
~~~

# Scalability

Index scoped settlement and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous settlement unchanged.

# Serialization

Versioned scope, ExternalReceipt, exact component splits and original operation, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD240 observed leaves unresolved until USD200 principal plus USD40 charges qualified.
