<!-- Recover original movement result; planned design only, no implementation claimed. -->

# Ownership

This file owns recover original movement result for OperationId, digest and scoped receipt.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Identical intent resolves original; differing digest conflicts

# Integration

~~~text
Scoped OperationId, digest and scoped receipt
   ↓
Recover original movement result
   ↓
Authorized operation receipt view
~~~

# Scalability

Index by scoped operation receipt key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for operation receipt.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, OperationId, digest and scoped receipt, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Lost acknowledgement returns one original receipt.
