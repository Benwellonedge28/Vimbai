<!-- Bind exact qualified recipient identity in acceptance evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact qualified recipient identity in acceptance evidence.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Equal carton counts with changed recipients cannot authorize recovery

# Integration

~~~text
Identity authority and original scoped receipt
   ↓
Bind exact qualified recipient identity in acceptance evidence
   ↓
Delivery evidence recovery
~~~

# Scalability

Page scoped recipient reference evidence at a fixed cut with configured work limits

# Determinism

Pin recipient reference identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any recipient reference metadata; Safe Rust only

# Errors

Absent or incompatible recipient reference evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed recipient reference quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Seven accepted with swapped custodian refused
