<!-- Record qualified missed-connection status reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Record qualified missed-connection status reference.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Absent transfer observation not automatically missed

# Integration

~~~text
Scoped event and connection references
   ↓
Record qualified missed-connection status reference
   ↓
Transport support timeline
~~~

# Scalability

Page scoped missed connection evidence at a fixed cut with configured work limits

# Determinism

Pin missed connection identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any missed connection metadata; Safe Rust only

# Errors

Absent or incompatible missed connection evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed missed connection quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Missing scan doesn't set missed flag
