<!-- Record warehouse rename separately; planned design only, no implementation claimed. -->

# Ownership

This file owns record warehouse rename separately for WarehouseId and effective name revision.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Alias change cannot mutate prior location or movements

# Integration

~~~text
Scoped WarehouseId and effective name revision
   ↓
Record warehouse rename separately
   ↓
Authorized reorganisation view
~~~

# Scalability

Index by scoped reorganisation key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for reorganisation.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, WarehouseId and effective name revision, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Original warehouse ID can query history after rename.
