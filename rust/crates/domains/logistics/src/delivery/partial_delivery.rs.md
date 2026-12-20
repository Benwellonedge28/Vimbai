<!-- Maintain qualified partial receipt count and residual status; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain qualified partial receipt count and residual status.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Held item not accepted

# Integration

~~~text
Recipient proof and warehouse counts
   ↓
Maintain qualified partial receipt count and residual status
   ↓
Delivery status
~~~

# Scalability

Page scoped partial delivery evidence at a fixed cut with configured work limits

# Determinism

Pin partial delivery identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any partial delivery metadata; Safe Rust only

# Errors

Absent or incompatible partial delivery evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed partial delivery quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Ten dispatch eight custody seven accepted, two unconfirmed
