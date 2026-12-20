<!-- Store authorized location evidence as typed observation; planned design only, no implementation claimed. -->

# Ownership

This file owns Store authorized location evidence as typed observation.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Do not guarantee exact current location from stale sample

# Integration

~~~text
Qualified tracking source and cut
   ↓
Store authorized location evidence as typed observation
   ↓
Scoped tracking view
~~~

# Scalability

Page scoped location observation evidence at a fixed cut with configured work limits

# Determinism

Pin location observation identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any location observation metadata; Safe Rust only

# Errors

Absent or incompatible location observation evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed location observation quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Stale location marked stale; no protected foreign disclosure
