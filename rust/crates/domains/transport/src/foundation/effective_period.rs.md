<!-- Represent half-open time periods for reservations evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent half-open time periods for reservations evidence.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Adjacent windows do not overlap; unknown expiry doesn't imply release

# Integration

~~~text
Qualified time scopes and reservation proofs
   ↓
Represent half-open time periods for reservations evidence
   ↓
Capacity reader
~~~

# Scalability

Page scoped effective period evidence at a fixed cut with configured work limits

# Determinism

Pin effective period identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any effective period metadata; Safe Rust only

# Errors

Absent or incompatible effective period evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed effective period quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** 08–09 distinct from09–10
