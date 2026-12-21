<!-- Create planned milestone evidence baseline; planned design only, no implementation claimed. -->

# Ownership

This file owns Create planned milestone evidence baseline.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Expected 10 cannot be used as confirmed 8 or accepted 7

# Integration

~~~text
Published itinerary and quantity basis
   ↓
Create planned milestone evidence baseline
   ↓
Milestone comparison
~~~

# Scalability

Page scoped expected milestone evidence at a fixed cut with configured work limits

# Determinism

Pin expected milestone identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any expected milestone metadata; Safe Rust only

# Errors

Absent or incompatible expected milestone evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed expected milestone quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Planned quantity retained separately from actual stage quantities
