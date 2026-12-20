<!-- Select explicit time proof and half-open validity windows; planned design only, no implementation claimed. -->

# Ownership

This file owns Select explicit time proof and half-open validity windows.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Earlier accepted price and provenance stay immutable; later editions apply only in qualified contexts. R2 price12 activation later than prior R1 price10 quote.

# Integration

~~~text
Qualified scoped temporal condition records and original exact edition references
   ↓
Select explicit time proof and half-open validity windows
   ↓
catalogue pricing readers and reviewers
~~~

# Scalability

Index scoped temporal condition records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying temporal condition; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving temporal condition metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible temporal condition proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified temporal condition status with exact values

# Testing

**Proposed; NotRun.** R2 price12 activation later than prior R1 price10 quote
