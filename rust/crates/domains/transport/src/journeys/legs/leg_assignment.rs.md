<!-- Record owner-qualified scoped leg assignment metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns Record owner-qualified scoped leg assignment metadata.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Stale revision and writer epoch can't override current assignment

# Integration

~~~text
Qualified assignment receipt and plan refs
   ↓
Record owner-qualified scoped leg assignment metadata
   ↓
Journey record reader
~~~

# Scalability

Page scoped leg assignment evidence at a fixed cut with configured work limits

# Determinism

Pin leg assignment identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any leg assignment metadata; Safe Rust only

# Errors

Absent or incompatible leg assignment evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed leg assignment quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Buffered epoch7 assignment rejected after epoch8
