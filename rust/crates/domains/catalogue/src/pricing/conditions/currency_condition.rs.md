<!-- Require explicit denomination and compatible currency proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Require explicit denomination and compatible currency proof.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Earlier accepted price and provenance stay immutable; later editions apply only in qualified contexts. Unqualified mixed currencies do not overwrite R1.

# Integration

~~~text
Qualified scoped currency condition records and original exact edition references
   ↓
Require explicit denomination and compatible currency proof
   ↓
catalogue pricing readers and reviewers
~~~

# Scalability

Index scoped currency condition records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying currency condition; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving currency condition metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible currency condition proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified currency condition status with exact values

# Testing

**Proposed; NotRun.** Unqualified mixed currencies do not overwrite R1
