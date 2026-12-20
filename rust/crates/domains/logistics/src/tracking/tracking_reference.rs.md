<!-- Bind exact scoped tracking reference and evidence stable ID; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact scoped tracking reference and evidence stable ID.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

No label-only cross-Book matches

# Integration

~~~text
Qualified tracking identity and scope
   ↓
Bind exact scoped tracking reference and evidence stable ID
   ↓
Tracking search
~~~

# Scalability

Page scoped tracking reference evidence at a fixed cut with configured work limits

# Determinism

Pin tracking reference identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any tracking reference metadata; Safe Rust only

# Errors

Absent or incompatible tracking reference evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed tracking reference quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** 501 scoped rows page at cutoff; no foreign counts
