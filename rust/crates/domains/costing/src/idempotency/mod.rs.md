# Ownership

This file owns classification of replays and changed requests for cost capture.

# Does not own

This file does not own writer grant decisions, Accounting recognition or Ledger posting.

# Invariants

Original operation ID plus scoped payload revision binds to one authoritative capture receipt.

# Integration

~~~text
capture request and qualified receipt
   ↓
idempotency dispatcher
   ↓
capture coordinator
~~~

# Scalability

Batch bounded scoped lookups without a semantic history cap.

# Determinism

Use Book scope, original operation and payload edition instead of valuated totals.

# Resource safety

Resolve the original receipt before a second capture; a revoked writer cannot finalize provisional capture.

# Errors

OriginalReceipt, PayloadConflict and WriterRevoked are distinct decisions.

# Serialization

Version book_scope, operation_id, payload_revision, optional capture_receipt_id and status.

# Testing

Proposed; NotRun. Commit then lose acknowledgement; original replay returns the existing receipt, changed payload conflicts, and revoked writer cannot finalize provisional work.

Provenance: pinned owner source, line 3000; original design case `rust/crates/domains/costing/COSTING-ACCEPTANCE-149.md#S`.
