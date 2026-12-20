<!-- Record qualified reported arrivals by exact stop occurrence; planned design only, no implementation claimed. -->

# Ownership

This file owns Record qualified reported arrivals by exact stop occurrence.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Arrival is not delivery or completion

# Integration

~~~text
Carrier observation and frozen plan
   ↓
Record qualified reported arrivals by exact stop occurrence
   ↓
Trip history
~~~

# Scalability

Page scoped stop arrival evidence at a fixed cut with configured work limits

# Determinism

Pin stop arrival identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any stop arrival metadata; Safe Rust only

# Errors

Absent or incompatible stop arrival evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed stop arrival quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Arrival for seven doesn't qualify rest or posting
