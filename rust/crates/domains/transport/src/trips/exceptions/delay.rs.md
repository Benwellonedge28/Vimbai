<!-- Store observed delayed outcomes separate from missing ones; planned design only, no implementation claimed. -->

# Ownership

This file owns Store observed delayed outcomes separate from missing ones.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

No outcome isn't delayed or failed by default

# Integration

~~~text
Qualified stage and scheduling evidence
   ↓
Store observed delayed outcomes separate from missing ones
   ↓
Reporting review
~~~

# Scalability

Page scoped delay evidence at a fixed cut with configured work limits

# Determinism

Pin delay identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any delay metadata; Safe Rust only

# Errors

Absent or incompatible delay evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed delay quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Two missing observations remain unknown
