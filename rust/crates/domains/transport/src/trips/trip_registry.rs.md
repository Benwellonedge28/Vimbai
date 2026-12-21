<!-- Expose scoped trip lookup and pagination at fixed watermark; planned design only, no implementation claimed. -->

# Ownership

This file owns Expose scoped trip lookup and pagination at fixed watermark.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Protected counts not returned across tenant

# Integration

~~~text
Qualified trip facts and access owner result
   ↓
Expose scoped trip lookup and pagination at fixed watermark
   ↓
Trip view API
~~~

# Scalability

Page scoped trip registry evidence at a fixed cut with configured work limits

# Determinism

Pin trip registry identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any trip registry metadata; Safe Rust only

# Errors

Absent or incompatible trip registry evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed trip registry quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** New event excluded from old cursor; access revocation denies
