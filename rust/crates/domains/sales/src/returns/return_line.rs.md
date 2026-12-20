<!-- Bind exact line and source return evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact line and source return evidence.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

A return/replay requires exact owner identity and cannot award a second unit. Losing contender never qualifies unit count or credit.

# Integration

~~~text
Qualified scoped return line records and original exact edition references
   ↓
Bind exact line and source return evidence
   ↓
sales returns readers and reviewers
~~~

# Scalability

Index scoped return line records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying return line; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving return line metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible return line proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified return line status with exact values

# Testing

**Proposed; NotRun.** Losing contender never qualifies unit count or credit
