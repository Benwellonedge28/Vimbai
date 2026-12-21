<!-- Validate option units and dimensions at fixed definition revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate option units and dimensions at fixed definition revision.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Component IDs and typed terms must be qualified; invalid graph or units fail before activation. Same numeric quantity with wrong dimension rejected.

# Integration

~~~text
Qualified scoped dimensional validation records and original exact edition references
   ↓
Validate option units and dimensions at fixed definition revision
   ↓
catalogue attributes readers and reviewers
~~~

# Scalability

Index scoped dimensional validation records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying dimensional validation; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving dimensional validation metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible dimensional validation proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified dimensional validation status with exact values

# Testing

**Proposed; NotRun.** Same numeric quantity with wrong dimension rejected
