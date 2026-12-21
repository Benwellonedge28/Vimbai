<!-- Define stable scoped travel record keys; planned design only, no implementation claimed. -->

# Ownership

This file owns Define stable scoped travel record keys.

# Does not own

This file does not own Physical direction, routing execution, authority issuance, equipment actuation, financial settlement or posting.

# Invariants

Matching counts or labels cannot override custodian and participant identity

# Integration

~~~text
Verified Book and party ids
   ↓
Define stable scoped travel record keys
   ↓
Transport repositories
~~~

# Scalability

Page scoped identifiers evidence at a fixed cut with configured work limits

# Determinism

Pin identifiers identity, source revision and cutoff and reapply an original receipt only idempotently

# Resource safety

Verify current scope before leaking any identifiers metadata; Safe Rust only

# Errors

Absent or incompatible identifiers evidence stays unresolved without operational effect

# Serialization

Exact scoped source and typed identifiers quantity, timestamps and qualification evidence

# Testing

**Proposed; NotRun.** Migration swapped participant refs with same row count refuses
