<!-- Track observed departure evidence distinct from transfer; planned design only, no implementation claimed. -->

# Ownership

This file owns Track observed departure evidence distinct from transfer.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Observation does not move custody

# Integration

~~~text
Qualified carrier fact and scoped trip
   ↓
Track observed departure evidence distinct from transfer
   ↓
Carrier timeline
~~~

# Scalability

Page scoped departure evidence at a fixed cut with configured work limits

# Determinism

Pin departure identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any departure metadata; Safe Rust only

# Errors

Absent or incompatible departure evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed departure quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Departed eight but no matching recipient acceptance doesn't hand over
