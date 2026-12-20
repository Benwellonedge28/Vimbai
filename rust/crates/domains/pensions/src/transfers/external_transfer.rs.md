<!-- Join sending and receiving evidence by exact references; planned design only, no implementation claimed. -->

# Ownership

This file owns join sending and receiving evidence by exact references for ExternalTransferId, scheme identifiers and confirmation levels.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Equivalent cash amount does not prove transfer

# Integration

~~~text
Scoped ExternalTransferId, scheme identifiers and confirmation levels
   ↓
Join sending and receiving evidence by exact references
   ↓
Authorized external transfer review
~~~

# Scalability

Index scoped external transfer at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing external transfer and history.

# Serialization

Versioned scope, ExternalTransferId, scheme identifiers and confirmation levels, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD500 target acknowledgement lacking acceptance unresolved.
