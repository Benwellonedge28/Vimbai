<!-- Bind exact authoritative recognition result; planned design only, no implementation claimed. -->

# Ownership

This file owns Durable scoped owner proof.

# Does not own

This file does not own Executing journal.

# Invariants

Matching totals or response envelope cannot certify effect; query exact original IDs.

# Integration

~~~text
Ledger owner readback
   ↓
Bind exact authoritative recognition result
   ↓
AR view
~~~

# Scalability

Index original request ID.

# Determinism

Pin digest and epoch.

# Resource safety

No refresh mutates.

# Errors

ReceiptMismatch.

# Serialization

Operation, debtor and journal IDs.

# Testing

**Proposed; NotRun.** Lost application reply recovers once only.
