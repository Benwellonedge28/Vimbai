<!-- Use scoped return rules without authorizing posting; planned design only, no implementation claimed. -->

# Ownership

This file owns Use scoped return rules without authorizing posting.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

A return/replay requires exact owner identity and cannot award a second unit. Last-unit admission requires qualified owner comparison and current revision.

# Integration

~~~text
Qualified scoped return policy records and original exact edition references
   ↓
Use scoped return rules without authorizing posting
   ↓
sales returns readers and reviewers
~~~

# Scalability

Index scoped return policy records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying return policy; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving return policy metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible return policy proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified return policy status with exact values

# Testing

**Proposed; NotRun.** Last-unit admission requires qualified owner comparison and current revision
