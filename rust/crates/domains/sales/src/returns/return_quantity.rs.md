<!-- Sales contract: return quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns Bound return accounting quantities.

# Does not own

This file does not own Warehouse movements and payment outcomes.

# Invariants

Accepted return amount not above authorized or sold eligible quantity

# Integration

~~~text
Original sale and qualified receipt refs
   ↓
Sales contract: return quantity
   ↓
Return admission
~~~

# Scalability

Aggregate by scoped line and exact unit

# Determinism

Dedup on owner evidence and operation

# Resource safety

Guard checked arithmetic for residual

# Errors

Replay mismatch and over-return different

# Serialization

Authorized and received units with refs

# Testing

**Proposed; NotRun.** Authorize two, receive one and preserve one pending
