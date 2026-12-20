<!-- Read scoped collection-point occurrence references only; planned design only, no implementation claimed. -->

# Ownership

This file owns Read scoped collection-point occurrence references only.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Appointment, plan or request never confirms pickup

# Integration

~~~text
Qualified point reference and independent pickup outcome
   ↓
Read scoped collection-point occurrence references only
   ↓
Delivery read model
~~~

# Scalability

Page scoped collection point delivery evidence at a fixed cut with configured work limits

# Determinism

Pin collection point delivery identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any collection point delivery metadata; Safe Rust only

# Errors

Absent or incompatible collection point delivery evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed collection point delivery quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Accepted service with missing carrier proof remains unverified
