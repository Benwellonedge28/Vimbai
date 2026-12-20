<!-- Qualify purchase confirmation; planned design only, no implementation claimed. -->

# Ownership

This file owns Show commercial and posting evidence at distinct states.

# Does not own

This file does not own Journal commitment or payment.

# Invariants

Supplier invoice acceptance never proves posting

# Integration

~~~text
Purchase, Payables and Ledger receipts
   ↓
Qualify purchase confirmation
   ↓
Purchase status projection
~~~

# Scalability

Request just qualified operation outcomes

# Determinism

Independent owner cuts preserved

# Resource safety

No new posting request while previous unknown

# Errors

Posting unknown is not unposted

# Serialization

Confirmation, evidence kind, source cut

# Testing

**Proposed; NotRun.** Invoice accepted, posting unknown, no payment inferred
