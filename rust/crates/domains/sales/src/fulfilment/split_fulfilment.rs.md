<!-- Project distinct scoped split work IDs and exact partial totals; planned design only, no implementation claimed. -->

# Ownership

This file owns Project distinct scoped split work IDs and exact partial totals.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Bounded processing retains checkpoint context and leaves unprocessed remainder visibly incomplete. Resume large order after checkpoint without duplicate item or silent remainder.

# Integration

~~~text
Qualified scoped split fulfilment records and original exact edition references
   ↓
Project distinct scoped split work IDs and exact partial totals
   ↓
sales fulfilment readers and reviewers
~~~

# Scalability

Index scoped split fulfilment records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying split fulfilment; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving split fulfilment metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible split fulfilment proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified split fulfilment status with exact values

# Testing

**Proposed; NotRun.** Resume large order after checkpoint without duplicate item or silent remainder
