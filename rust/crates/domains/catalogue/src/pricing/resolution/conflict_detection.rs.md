<!-- Return explicit incompatible candidate findings; planned design only, no implementation claimed. -->

# Ownership

This file owns Return explicit incompatible candidate findings.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Earlier accepted price and provenance stay immutable; later editions apply only in qualified contexts. Equal rank cannot choose item by arrival order or reprice historical quote.

# Integration

~~~text
Qualified scoped conflict detection records and original exact edition references
   ↓
Return explicit incompatible candidate findings
   ↓
catalogue pricing readers and reviewers
~~~

# Scalability

Index scoped conflict detection records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying conflict detection; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving conflict detection metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible conflict detection proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified conflict detection status with exact values

# Testing

**Proposed; NotRun.** Equal rank cannot choose item by arrival order or reprice historical quote
