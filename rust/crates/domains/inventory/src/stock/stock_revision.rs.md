<!-- Fence count adjustment on current balance; planned design only, no implementation claimed. -->

# Ownership

This file owns fence count adjustment on current balance for PositionKey, CountRevision and ExpectedStockRevision.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Apply counted delta to latest balance under authorized comparison

# Integration

~~~text
Scoped PositionKey, CountRevision and ExpectedStockRevision
   ↓
Fence count adjustment on current balance
   ↓
Authorized stock revision view
~~~

# Scalability

Index by scoped stock revision key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for stock revision.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, PositionKey, CountRevision and ExpectedStockRevision, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Count 8 against 10 does not overwrite live 13.
