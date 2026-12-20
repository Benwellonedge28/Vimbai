<!-- Bind local timestamp and explicit offset to evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind local timestamp and explicit offset to evidence.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Duplicated wall time not resolved by arrival order

# Integration

~~~text
Time-zone-qualified published edition
   ↓
Bind local timestamp and explicit offset to evidence
   ↓
Timetable audit
~~~

# Scalability

Page scoped temporal context evidence at a fixed cut with configured work limits

# Determinism

Pin temporal context identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any temporal context metadata; Safe Rust only

# Errors

Absent or incompatible temporal context evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed temporal context quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Same events reversed produce same published timestamp
