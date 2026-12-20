<!-- Correlate optional photo observation as secondary evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Correlate optional photo observation as secondary evidence.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Photo alone never qualifies delivery

# Integration

~~~text
Scoped file ref and source timestamp
   ↓
Correlate optional photo observation as secondary evidence
   ↓
Evidence history
~~~

# Scalability

Page scoped photograph reference evidence at a fixed cut with configured work limits

# Determinism

Pin photograph reference identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any photograph reference metadata; Safe Rust only

# Errors

Absent or incompatible photograph reference evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed photograph reference quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Photo and coordinates only remains unproved
