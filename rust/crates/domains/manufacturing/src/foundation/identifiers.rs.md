<!-- Scope ordinary work evidence identity; planned design only, no implementation claimed. -->

# Ownership

This file owns scope ordinary work evidence identity for BookId, WorkOrderId and WorkEventId.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Reused labels do not mint another event; compare original digest

# Integration

~~~text
Scoped BookId, WorkOrderId and WorkEventId
   ↓
Scope ordinary work evidence identity
   ↓
Authorized identifiers view
~~~

# Scalability

Index by scoped identifiers key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for identifiers.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, BookId, WorkOrderId and WorkEventId, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Commit lost reply resolves same event and version.
