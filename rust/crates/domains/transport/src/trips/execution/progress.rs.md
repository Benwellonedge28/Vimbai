<!-- Display observed progress and missing outcomes without inference; planned design only, no implementation claimed. -->

# Ownership

This file owns Display observed progress and missing outcomes without inference.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Unknown progress not failed or complete

# Integration

~~~text
Qualified trip stage observations at cut
   ↓
Display observed progress and missing outcomes without inference
   ↓
Status report
~~~

# Scalability

Page scoped progress evidence at a fixed cut with configured work limits

# Determinism

Pin progress identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any progress metadata; Safe Rust only

# Errors

Absent or incompatible progress evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed progress quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Ten eligible eight observed five completed, two unknown
