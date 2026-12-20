<!-- Separate exact replay from same-value differing evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Separate exact replay from same-value differing evidence.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Identical counts not idempotency key

# Integration

~~~text
Original scoped observation identity and digest
   ↓
Separate exact replay from same-value differing evidence
   ↓
Tracking admission
~~~

# Scalability

Page scoped duplicate detection evidence at a fixed cut with configured work limits

# Determinism

Pin duplicate detection identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any duplicate detection metadata; Safe Rust only

# Errors

Absent or incompatible duplicate detection evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed duplicate detection quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Lost reply replays custody result once and refuses swapped owner
