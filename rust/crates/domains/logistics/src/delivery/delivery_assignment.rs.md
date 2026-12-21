<!-- Retain externally qualified carrier assignment pointer; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain externally qualified carrier assignment pointer.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Accepted service request doesn't verify carrier pickup or trip

# Integration

~~~text
Carrier decision reference and scoped service request
   ↓
Retain externally qualified carrier assignment pointer
   ↓
Delivery operations read view
~~~

# Scalability

Page scoped delivery assignment evidence at a fixed cut with configured work limits

# Determinism

Pin delivery assignment identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any delivery assignment metadata; Safe Rust only

# Errors

Absent or incompatible delivery assignment evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed delivery assignment quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Missing carrier confirmation leaves unverified
