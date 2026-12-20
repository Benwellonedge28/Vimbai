<!-- Record exact recipient-qualified portion independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Record exact recipient-qualified portion independently.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Return and redelivery are separately observed

# Integration

~~~text
Scoped parcel records and recipient proofs
   ↓
Record exact recipient-qualified portion independently
   ↓
Proof projection
~~~

# Scalability

Page scoped partial delivery evidence at a fixed cut with configured work limits

# Determinism

Pin partial delivery identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any partial delivery metadata; Safe Rust only

# Errors

Absent or incompatible partial delivery evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed partial delivery quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Three accepted one pending later return no refund inferred
