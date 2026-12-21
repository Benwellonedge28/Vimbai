<!-- Link owner-qualified observation to precise milestone; planned design only, no implementation claimed. -->

# Ownership

This file owns Link owner-qualified observation to precise milestone.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Only exact scoped actual counts update milestone view

# Integration

~~~text
Qualified warehouse or carrier observations
   ↓
Link owner-qualified observation to precise milestone
   ↓
Tracking evidence reader
~~~

# Scalability

Page scoped actual milestone evidence at a fixed cut with configured work limits

# Determinism

Pin actual milestone identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any actual milestone metadata; Safe Rust only

# Errors

Absent or incompatible actual milestone evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed actual milestone quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Carrier 10 and warehouse8 as different milestone types
