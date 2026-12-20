<!-- Keep source-qualified departure quantity basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep source-qualified departure quantity basis.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Looks like same shipment but departure can't substitute custody acceptance

# Integration

~~~text
Carrier evidence and scoped carton IDs
   ↓
Keep source-qualified departure quantity basis
   ↓
Shipment dashboard
~~~

# Scalability

Page scoped departure observation evidence at a fixed cut with configured work limits

# Determinism

Pin departure observation identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any departure observation metadata; Safe Rust only

# Errors

Absent or incompatible departure observation evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed departure observation quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** 10 dispatch doesn't yield 10 received
