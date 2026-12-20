<!-- Preserve ordered occurrence refs by frozen edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve ordered occurrence refs by frozen edition.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Repeated stop names aren't same occurrence

# Integration

~~~text
Qualified plan revision and stable occurrence IDs
   ↓
Preserve ordered occurrence refs by frozen edition
   ↓
Journey timeline
~~~

# Scalability

Page scoped leg sequence evidence at a fixed cut with configured work limits

# Determinism

Pin leg sequence identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any leg sequence metadata; Safe Rust only

# Errors

Absent or incompatible leg sequence evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed leg sequence quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** A-first and A-last preserve distinct ids
