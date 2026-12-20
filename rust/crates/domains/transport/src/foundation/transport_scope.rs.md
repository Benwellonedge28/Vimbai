<!-- Scope evidence queries to explicit Book and authorized actor; planned design only, no implementation claimed. -->

# Ownership

This file owns Scope evidence queries to explicit Book and authorized actor.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Cursor preserves cut but not historical authorization

# Integration

~~~text
Book scope and access facts
   ↓
Scope evidence queries to explicit Book and authorized actor
   ↓
Transport read APIs
~~~

# Scalability

Page scoped transport scope evidence at a fixed cut with configured work limits

# Determinism

Pin transport scope identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any transport scope metadata; Safe Rust only

# Errors

Absent or incompatible transport scope evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed transport scope quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Revocation before second page hides further protected data
