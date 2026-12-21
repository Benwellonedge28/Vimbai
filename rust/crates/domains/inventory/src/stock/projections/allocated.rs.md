<!-- Project only durable reservations; planned design only, no implementation claimed. -->

# Ownership

This file owns project only durable reservations for StockRevision and reservation receipts.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Pending requests cannot consume projection capacity twice

# Integration

~~~text
Scoped StockRevision and reservation receipts
   ↓
Project only durable reservations
   ↓
Authorized allocated view
~~~

# Scalability

Index by scoped allocated key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for allocated.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, StockRevision and reservation receipts, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Competing requests yield at most one allocated six.
