<!-- Select explicit candidate scope and evaluated edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Select explicit candidate scope and evaluated edition.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Earlier accepted price and provenance stay immutable; later editions apply only in qualified contexts. Latest publication doesn't supersede accepted policy pin R1.

# Integration

~~~text
Qualified scoped candidate selection records and original exact edition references
   ↓
Select explicit candidate scope and evaluated edition
   ↓
catalogue pricing readers and reviewers
~~~

# Scalability

Index scoped candidate selection records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying candidate selection; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving candidate selection metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible candidate selection proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified candidate selection status with exact values

# Testing

**Proposed; NotRun.** Latest publication doesn't supersede accepted policy pin R1
