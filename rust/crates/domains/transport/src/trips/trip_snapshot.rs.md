<!-- Pin immutable read cut for qualified trip facts; planned design only, no implementation claimed. -->

# Ownership

This file owns Pin immutable read cut for qualified trip facts.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Historical reader cannot leak protected counts

# Integration

~~~text
Trip store and current access
   ↓
Pin immutable read cut for qualified trip facts
   ↓
Reporting/cursors
~~~

# Scalability

Page scoped trip snapshot evidence at a fixed cut with configured work limits

# Determinism

Pin trip snapshot identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any trip snapshot metadata; Safe Rust only

# Errors

Absent or incompatible trip snapshot evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed trip snapshot quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Later event not visible with earlier snapshot
