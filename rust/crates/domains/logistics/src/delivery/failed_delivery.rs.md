<!-- Track qualified failed attempt without automatic return; planned design only, no implementation claimed. -->

# Ownership

This file owns Track qualified failed attempt without automatic return.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Case open is not independently accepted return

# Integration

~~~text
Qualified failed observation and separate return fact
   ↓
Track qualified failed attempt without automatic return
   ↓
Delivery review
~~~

# Scalability

Page scoped failed delivery evidence at a fixed cut with configured work limits

# Determinism

Pin failed delivery identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any failed delivery metadata; Safe Rust only

# Errors

Absent or incompatible failed delivery evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed failed delivery quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Missing carton case does not issue refund
