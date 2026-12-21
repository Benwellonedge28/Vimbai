<!-- Stage scoped return intent with exact eligible quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns Stage scoped return intent with exact eligible quantity.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

A return/replay requires exact owner identity and cannot award a second unit. Two same-revision last-unit candidates only one effect.

# Integration

~~~text
Qualified scoped return request records and original exact edition references
   ↓
Stage scoped return intent with exact eligible quantity
   ↓
sales returns readers and reviewers
~~~

# Scalability

Index scoped return request records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying return request; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving return request metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible return request proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified return request status with exact values

# Testing

**Proposed; NotRun.** Two same-revision last-unit candidates only one effect
