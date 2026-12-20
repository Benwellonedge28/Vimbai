<!-- Correlate reported checkpoint observations independent of permission; planned design only, no implementation claimed. -->

# Ownership

This file owns Correlate reported checkpoint observations independent of permission.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Reported crossing not permit or receiving authority proof

# Integration

~~~text
Qualified external checkpoint record
   ↓
Correlate reported checkpoint observations independent of permission
   ↓
Administrative trip history
~~~

# Scalability

Page scoped checkpoint evidence at a fixed cut with configured work limits

# Determinism

Pin checkpoint identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any checkpoint metadata; Safe Rust only

# Errors

Absent or incompatible checkpoint evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed checkpoint quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Crossing with unrelated permit leaves cargo eligibility pending
