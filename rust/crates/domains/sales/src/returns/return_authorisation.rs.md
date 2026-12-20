<!-- Bind approval proof to exact quantity and prior state; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind approval proof to exact quantity and prior state.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

A return/replay requires exact owner identity and cannot award a second unit. Changed payload same operation rejected.

# Integration

~~~text
Qualified scoped return authorisation records and original exact edition references
   ↓
Bind approval proof to exact quantity and prior state
   ↓
sales returns readers and reviewers
~~~

# Scalability

Index scoped return authorisation records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying return authorisation; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving return authorisation metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible return authorisation proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified return authorisation status with exact values

# Testing

**Proposed; NotRun.** Changed payload same operation rejected
