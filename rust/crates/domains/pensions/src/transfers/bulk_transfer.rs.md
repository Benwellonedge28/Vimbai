<!-- Check each member identity implication separately; planned design only, no implementation claimed. -->

# Ownership

This file owns check each member identity implication separately for TransferBatch, scoped member keys and receipt map.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Totals not proof against swapped member bindings

# Integration

~~~text
Scoped TransferBatch, scoped member keys and receipt map
   ↓
Check each member identity implication separately
   ↓
Authorized bulk transfer review
~~~

# Scalability

Index scoped bulk transfer at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing bulk transfer and history.

# Serialization

Versioned scope, TransferBatch, scoped member keys and receipt map, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Same combined amount fails when members reassigned.
