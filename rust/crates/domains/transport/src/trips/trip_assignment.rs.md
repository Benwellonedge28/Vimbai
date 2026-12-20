<!-- Report scoped assignment fact from owner-issued receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns Report scoped assignment fact from owner-issued receipt.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Current plan approval cannot cover changed vehicle or Book

# Integration

~~~text
Qualified assignment outcome and exact plan digest
   ↓
Report scoped assignment fact from owner-issued receipt
   ↓
Trip evidence timeline
~~~

# Scalability

Page scoped trip assignment evidence at a fixed cut with configured work limits

# Determinism

Pin trip assignment identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any trip assignment metadata; Safe Rust only

# Errors

Absent or incompatible trip assignment evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed trip assignment quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Reject stale buffered assignment after new generation
