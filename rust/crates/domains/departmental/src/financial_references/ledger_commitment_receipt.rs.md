<!-- Original Ledger proof distinction; planned design only, no implementation claimed. -->

# Ownership

This file owns verify financial commitment posting readback.

# Does not own

This file does not own submitting journal or changing amounts.

# Invariants

An accepted internal service with eligible USD15 plus draft journal is not posted; original durable receipt is required.

# Integration

~~~text
Scoped original posting ID and owner proof
   ↓
Original Ledger proof distinction
   ↓
Departmental finance display
~~~

# Scalability

Lookup by stable source and Book.

# Determinism

Match scope, exact amount and original effect ID.

# Resource safety

Wrong-Book identical totals must not qualify.

# Errors

PostingUnverified, ReceiptMismatch.

# Serialization

Retain draft and durable proof as typed separate fields.

# Testing

**Proposed; NotRun.** Withhold durable receipt, display no posted amount.
