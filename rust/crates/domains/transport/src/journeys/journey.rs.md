<!-- Keep demand and confirmed journey stages separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep demand and confirmed journey stages separately.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Unqualified forecast cannot fill confirmed reservation

# Integration

~~~text
Demand and scoped owner evidence
   ↓
Keep demand and confirmed journey stages separately
   ↓
Journey profile view
~~~

# Scalability

Page scoped journey evidence at a fixed cut with configured work limits

# Determinism

Pin journey identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any journey metadata; Safe Rust only

# Errors

Absent or incompatible journey evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed journey quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Requested four and confirmed3 leaves1 outstanding
