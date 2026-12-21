<!-- Attach departure observations to exact occurrence ID; planned design only, no implementation claimed. -->

# Ownership

This file owns Attach departure observations to exact occurrence ID.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Same named stop cannot merge A-first and A-last

# Integration

~~~text
Independent scoped carrier event
   ↓
Attach departure observations to exact occurrence ID
   ↓
Trip timeline
~~~

# Scalability

Page scoped stop departure evidence at a fixed cut with configured work limits

# Determinism

Pin stop departure identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any stop departure metadata; Safe Rust only

# Errors

Absent or incompatible stop departure evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed stop departure quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Repeated A stops remain separate
