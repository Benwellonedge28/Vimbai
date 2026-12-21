<!-- Qualify measured consumption independently of purchased quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify measured consumption independently of purchased quantity.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Purchased10 L cannot replace observed8 L

# Integration

~~~text
Qualified measurement and exact unit
   ↓
Qualify measured consumption independently of purchased quantity
   ↓
Consumption reports
~~~

# Scalability

Page scoped measurement binding evidence at a fixed cut with configured work limits

# Determinism

Pin measurement binding identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any measurement binding metadata; Safe Rust only

# Errors

Absent or incompatible measurement binding evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed measurement binding quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** 100 km and8 L gives8 L/100km, zero denominator not applicable
