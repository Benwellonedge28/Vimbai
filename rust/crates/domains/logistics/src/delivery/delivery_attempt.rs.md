<!-- Record observed attempted delivery independently from refusal and return; planned design only, no implementation claimed. -->

# Ownership

This file owns Record observed attempted delivery independently from refusal and return.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Attempt outcome doesn't create refund or change original shipment proof

# Integration

~~~text
Qualified observation and exception case references
   ↓
Record observed attempted delivery independently from refusal and return
   ↓
Delivery timeline
~~~

# Scalability

Page scoped delivery attempt evidence at a fixed cut with configured work limits

# Determinism

Pin delivery attempt identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any delivery attempt metadata; Safe Rust only

# Errors

Absent or incompatible delivery attempt evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed delivery attempt quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Missing carton case open and separate accepted return only
