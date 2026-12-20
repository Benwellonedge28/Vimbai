# Ownership

This file owns scoped import synchronization readback from durable import identity.

# Does not own

This file does not own posting, reconciliation or provider state changes.

# Invariants

A lost reply is not proof that import failed; look up the original durable outcome before any resubmission.

# Integration

~~~text
durable import receipts
   ↓
synchronization status
   ↓
offline import client
~~~

# Scalability

Use resumable scoped receipt lookup, not repeated full staging.

# Determinism

Original operation ID, payload edition and scope identify one readback.

# Resource safety

Do not publish a new receipt or import again while proof remains unresolved.

# Errors

PendingProof differs from PayloadConflict.

# Serialization

Keep operation_id, scope, request_revision, optional durable_receipt_id and status distinct.

# Testing

Proposed; NotRun. After durable import, lose the response. Original-ID retry recovers the same receipt without a row-count change; changed payload under that ID conflicts.

Provenance: pinned owner source, line 2627; original design case `rust/crates/domains/banking/BANKING-ACCEPTANCE-157.md#H`.
